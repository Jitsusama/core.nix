## Carrying a Quest

`mycelium carry QEST-... --to <machine>` takes a quest's work and its
sessions to another machine of the realm, as the person moves from one
laptop to another. The harness does what only it knows; the node puts it
in order and says each step:

1. `find`: the quest's sessions on this machine that can carry their own
   work, those running and those parked
   this boot. A machine not in reach
   is refused. So is this one, saying where the quest's sessions run:
   here already, with nothing to carry; on one other machine, which
   the person's own carry to this machine asks back where the person
   works on it; on several, named; or nowhere. That carry, `mycelium
   carry QEST-... --to` the machine it is typed on with no `--why`,
   runs no step there: it asks that machine's node the one-act
   `carry` a launcher asks (The Daemon Interface) and is refused an
   agent's process as that ask is. It prints one `find` line saying
   so, and then the node's answer or, where the node refuses or its
   answer is lost, a `find` line whose `state` is `failed` with why.
   The carry is the node's once asked: ending the command doesn't
   stop it, and an answer lost after the ask says the carry may
   still be under way. Where no node answers at its socket it says
   so, naming the socket.
   So is one to a worker (The Link) whose
   `declared` doesn't say `takes_carries`, as `tern is a worker that
   doesn't declare it takes carries, so nothing is carried there (a
   worker is lent by a provider's link, reaches a guarded network, or
   leaves within 30 days; where the machine that judged this read no
   answer from its own node of the networks it guards, any network
   tern says, probes for or was found to reach counts as guarded, and
   the carry may be asked again once that machine's node answers)`.
   So is every carry to a machine a provider's link lent, a machine made
   for agents and a worker that takes carries included, whose `declared`
   doesn't say `starts_carried`, since a session carried to one
   ended where it ran and started nowhere: the node answers
   `"Takes"` for any arrival there, and refuses a carry of its own,
   with `tern is a room or a worker, where a carried session doesn't
   start yet, so nothing is carried there and each session stays
   where it runs; start a new session there instead`. What is said
   below of a carry to a made machine or a worker holds for one that
   says it.
   So is a carry whose sessions' starts the
   machine wouldn't take: the node is asked `"Takes"` once, with each
   session's arrival and the quest's own, and its refusal is said, as
   `HARBOR isn't carried to osprey now: this asks as a fenced agent,
   so it starts nothing held on a Mac: ...`, before any session is
   told to carry and end. Asked for the person's own carry, the
   node answers a session's arrival
   from its own machine as the look before a carry of its own does
   (below): refused where the fence it would start in there
   `holds_no_agent`, or where that machine's node may raise it to a
   strict fence that does, as `... the start that brings s-harbour
   back there would be refused: wren doesn't say it keeps the fence a
   carried session ran in, or its node is too old to say, so it may
   start ...`. One declaring the agent or the strict fence is refused
   a Mac whose node doesn't say `fences_held`, and a machine whose
   fence `runs` nothing, as that look refuses them. One declaring
   the agent fence is refused a Mac whose `declared` says
   `pi_fences_itself` as well, since pi lifts that fence there.
   One declaring none is an unfenced session's. Where that
   machine's strict fence `holds_no_agent`, it is read by who
   works there as its node says
   `attended`: it goes where a person does, and is refused where
   none does or the node doesn't say, since the person's carry
   declares the fence its session ran in and no node raises it.
   Where the node says no person works there, whatever its strict
   fence holds, that node starts the arrival strictly fenced as an
   agent's, so it is asked what that start is weighed by besides:
   refused where the strict fence `runs` nothing or none is
   declared, or on a Mac whose node doesn't say `fences_held`, as
   `... teal's node says no person works there, so it starts this
   one strictly fenced, and teal declares no way to run a command
   ...`. Where the node doesn't say who works there it is asked
   neither, as one too old to say and one just back in reach that
   hasn't said its machine again, so such an arrival may still be
   refused once there. An
   session's ask of itself is left to the
   look the node makes as it is told, which raises such a one
   to the agent fence. Where an agent
   not shown unfenced asks, it is judged in the stricter of that
   fence and the agent's own besides. The arrival of a session still
   running here is judged in the fence it runs in now, whatever a
   carry before it kept: the carry told next keeps that fence with
   its line, and the node remembers it while it runs where no line is
   kept, of a carry it proved the person asked, so the start declares
   what the ask judged however soon the session has gone. A machine
   the node
   doesn't carry to, as one it doesn't know, is left to placement,
   which answers for it as it did. The arrival of a quest's own trees
   starts no agent, so it is refused for none of these.
   Some starts are known only after the ask:
   a session that had ended before the carry, found as `pi-carry`
   carries what no running session held, and one an earlier carry left
   unstarted. The ask doesn't weigh those, and the hour's limits may
   still refuse them, so they start last (step 4).
2. `push`: before any is told, the node takes away each
   `<session>.cell.json` in the quest's scratch, under
   `handover/<this machine's name>/`, the name its node goes by in the
   realm,
   of a session it won't carry whose `<session>.done.json` is gone or
   started: an earlier carry's, refused or finished. One beside a done
   file not yet started, as a failed carry leaves it, stays, so a carry
   taken again keeps it; a cell beside such a done file is the newest
   carry's to write one for that session, though not always the one
   that wrote the done file. Anything there under a cell's name that
   is a folder is passed over, though one at the name of a session it
   will carry stops the carry, saying so.
   Then it writes `<session>.cell.json`
   there for each it will carry, replacing whole any an earlier carry
   put there: `{"session", "cell", "ties", "talk", "formed"}`,
   where `cell` is
   the session's address, uppercase; `ties` every `tie` record it
   holds with the cell at an end and a name a cell could go by at the
   other, whole and unfaded, so none a receptor made; and `talk` its
   `tie:<cell>` record, or null; and `formed` each `formed` record,
   whole, of a tree network the trees its presence holds make, so the
   node it arrives on can keep when that formed: at most 64, earliest
   `at` first, those at one time by name, and one whose `at` isn't a
   whole number last, so one left out forms afresh there. The file
   lies where sessions can write, so that node reads it as a claim,
   keeping at most 64 formed records itself, each only for a network
   the arriving session's own trees make. Nothing else of the cell
   travels, and an address holding `~` brings no ties. The ties are as
   they stood before any session was told, so talk in a session's last
   turn stays behind. Formed networks are asked for only where a
   session's trees make one.
   Where a cell can't be taken away, or the ties or formed networks
   can't be said or written, nothing is carried. A session that refuses
   writes no done file, and the node takes its cell away then, unless
   an earlier attempt's done file not yet started waits beside it; the
   others' cells stay, since they may still be carrying. One that
   doesn't carry in time, or refuses after the node stopped looking,
   keeps its cell until the next carry from here. A session refusing
   an earlier carry's steer still waiting for it is taken as refusing
   this one, and may yet carry without its cell. A handover shared
   already may take such a cell across first, so the reading node
   reads a cell only beside its done file. A cell goes only where its
   done file goes, in the same handover. The handover is the sessions'
   to write too, so a cell is the node's word only as far as the node
   reading it checks its `cell` against the arriving session's
   address as its own records say it, keeps only ties with that cell
   at an end and a `talk` keyed `tie:<cell>`, and takes their counts
   as the sessions' word. Then each is steered
   `{"act": "carry", "to": <machine>}`; the harness puts every tree it
   holds and the session's file into the quest's scratch, in that
   handover, writes `<session>.done.json` there saying what it put (at
   least `session`; the harness adds its folder and trees, within its
   home, and as `scratch` the archive of its quest's scratch, which
   that key's `file` names as `<session>.scratch.tar` beside the done
   file, or as that name with `.gz` after it where the archive
   goes gzipped: at most 64 MiB a file, 448 MiB and 16,384 entries
   in all,
   with the paths that stayed behind named, and as `timed` how long
   its packing took, as How Long Each Act Took says), and ends.
   The carry finds a done file, or a session's refusal, by looking at
   that handover: soon at first, each look twice as late as the one
   before, two seconds apart at the most. Where the machine's kernel
   gives a watch on a folder, as Linux does, one landing in the
   handover ends the wait for the next look. A handover is made by
   the first session that carries into it, so where none stands as
   the carry begins the watch is kept on the nearest folder above it
   that stands, no higher than the folder of every quest's scratch,
   and is laid on the handover as that is made. That folder is
   opened by its own name in the one above, never through a link,
   since each is the sessions' to write. What lands where no watch
   is laid is found by the next look.
   Once each has, `pi-carry QEST-... --to <machine>` carries what no
   session held. A carry whose hands are a node's runs none for it
   where that node says a run of `pi-carry` it asked carried the
   whole hypha and ended well, and the step says so as it goes on:
   `what no session of QEST-... held was carried by the run HERE's
   node asked, which it read as ended well, so this carry runs none
   for it`. Where the hypha's own done file was in the handover
   before this carry began, that node's word passes nothing over,
   since nothing starts from an earlier carry's: `pi-carry` runs,
   and the step says `HERE's node read the run it asked as ended
   well, but QEST-...'s own done file in the handover is from
   before this carry, so what no session held is carried again`.
   The carry's last look at the handover judges it the same either
   way, as below.
   A done file may say as `sessionParent` the log its session's file
   was rolled from: that key's `file` names it beside the done file,
   and the key's `bytes` say how large it is. A harness says so where
   the session's file it lays is a rolled one, which holds only what
   the session needs to go on: little crosses before the session
   starts, and the whole log follows. The node reads the key for one
   thing, to send that log to a worker the carry goes to (A Shared
   Quest); a done file without the key says its session's file is the
   whole log. A cell is read only with the done file it sits beside,
   as that session starts there. A carry taken again here takes away
   the cells of sessions an earlier attempt started, so the node there
   should read a cell as soon as it has the done file beside it.
   The handover is its sessions' to write, so a file there proves no
   carry. The node a session arrives on reads a cell only for a
   session a linked node asked it to start as a carry, within the
   hour, and only in the handover folder that start names, never
   through a link. The asking node marks a start `"carries": true`
   only where the person asked a carry's command, whatever the asker
   said of it, so no agent's start is read for a carry. It reads the
   cell each minute while the session runs there until it stands, and
   keeps it, its file gone or not, for a day after the session last ran
   there, so one resumed within the day stands as it again; a new carry
   of the session reads its cell afresh. It keeps them in memory
   alone, so a restart forgets them, and keeps at most 256, letting go
   the one whose session ran longest ago past that, but never one whose
   session runs. The session stands as that
   cell, its address an alias of it, unless another live session goes
   by the name, as any address, in any case, or two running there say
   it. Each field a tie brings is kept only as the tie kind writes it
   for the record it is, a pair's or a cell's talk: a pair's strength,
   never below none, its hour and today as two counts that fit 32
   bits, intents the mesh has and groups' names, each once, at most 64
   groups; a talk's hour, today and ties as counts. The
   folder a cell is read in is named for the machine the carry came
   from as its link names it, which is the name that machine's node
   goes by in the realm and the one its sessions write the folder
   under;
   the node logs each carry it lets go whose session ran there with no
   cell standing, naming the folder it read. On a
   machine nobody works at, every link's end is judged an agent's, so a
   person's carry there is started as an agent's start: counted among
   the 160 an hour and 640 its asker and the node may start, arriving as
   a new cell, and refused, where the limits or the person's stop
   refuse it, with no word of an orchestrator: it tells the person to
   carry to a machine a person works at, or, stopped, to resume starts
   there. A machine that keeps which one made it takes a made machine
   beside's relay as an agent's too, a person working on it or not,
   and with it the person's carry of a session from that made machine.
   Its start is an agent's: strict, or in the agent fence it declares
   only on a made machine's conditions (the link's key proved, the asker
   a link's end, the session told, an agent fence that opens no forge
   and no secret), booked as relayed from that made machine, and counted
   toward the agents of no known cell relayed from that made machine,
   160 an hour for each such made machine on the arriving machine where
   the link's key proved the relay and its end asked, and 480 an hour
   for every start no cell is charged for there together, which
   whoever empties a made machine meets. So a session that ran
   with a forge or a secret on the first machine lands without it, and
   one held strict isn't begun, as an arrival begins at home, where
   no strict start may. One that started has its arrival noted all
   the same, so the session stands as the cell it left as once its
   cell is read, where a person works on this machine and five
   things hold together: this machine's end of the link says its key
   proved that made machine, or its own dial reached it; the asker is a
   link's end; this machine's sessions run as an account of their
   own, so none opens its node's socket to say so; the start is word
   for word that made machine's arrival of the session; and that made
   machine's node marked it the person's carry. With any of them missing
   it is a new cell, or refused as above, as an agent's start shaped as
   a carry always is, and so it is where no person works, whose node
   looks at the carry as this step opens by saying; a carry refused
   that would have stood so says that, not that a new cell would
   have come. The note is the node's memory alone: one that starts
   again has forgotten it, and reads the session after as a cell of
   its own. No note is made of a session that stands on this machine
   as its arrival is asked, running or parked by its node's record
   or by its presence here, or woken by a pi host here with its
   own pi yet to name itself, for as long as a link's end takes
   such a wake as living, nor of one a cell is kept for here, as
   one carried away and back within the day has:
   each keeps what it stands as, with the ties it first came with,
   the log saying so, since a session on the made machine beside writes
   the handover its node reads a carry's sessions from, and the cell
   file read for a note. A carry only waited on, nothing read for
   it yet, gives way to the one noted after, which renews its hour.
   Where a person works on a machine
   that keeps no such record, a carry relayed by a link end
   judged an agent's is refused, saying the session whose claim made
   it one where one did, and otherwise what of its process did: no
   process the kernel names, an agent's unit or pi above it, none that
   can be read, a bar on gaining privileges or mounts of its own; and
   it is logged there too. A tie it brought said heard after its
   carry started or it arrived, whichever was earlier, counts as
   heard then, and stands for a day from when it was heard. A cell
   brings at most its 128 strongest ties, and no more than the most
   ties any one cell has at the arriving node, or one where it holds
   none. Each past the middle tie between two cells the node holds,
   or a message's where it holds none, is made as strong as it, so a
   forged file can't put its cell first among the ties of every cell
   it names. Each strength is weighed as it stands now, faded by the
   two hours' half-life from when it was heard, so an old strong tie
   counts for what it is now, and is weighed once, the first time the
   node weighs it: from then on it fades as a tie held there does.
   The file is the session's to write, so these bound a forged cell
   rather than prove it: the leaving node's own ties would. It is
   weighed as a hub by its cell's talk. The talk it brought, where
   it counts a message of the day, stands for a day from when it was
   heard, as a tie it brought does, saying its `today` and `ties`
   as its file said them, until the arriving node's own record of
   the cell, heard no earlier, counts a message the cell sent. Its
   `hour`, and that of a tie it brought, is said as brought, and
   as no more than its `today`, for an hour from when it was
   heard, and as none after: no message it counted is under an
   hour old by then, and a cell busy as it left would else be
   heard as busy for the day. A message
   sent to the cell moves that record's time and counts nothing in
   it, so of itself it leaves the brought talk standing. A talk
   brought that counts none yields to that record once it is heard
   no earlier. Carried on again, it brings that cell.
3. `share`: first each done file gathered is marked as going to
   the machine: `<session>.going` beside it, a line each, the
   session, the machine and the hash of the done file as the carry
   read it, written aside and renamed into place. A worker is sent
   a carry's files only where the carry is so marked for it (A
   Shared Quest), so a mark that can't be written, or a done file
   the carry holds no hash of, fails the step before the quest is
   shared, with nothing started, whatever the machine is, its line
   saying that each session waits in the handover here; a mark
   made before the one that failed stands. A carry made again writes
   the mark again, for the machine it goes to then. Nothing takes a
   mark away: the machine a failed carry went to, where that carry
   is never made again, is sent its files for as long as its done
   file stands as the mark names it: one machine by this mark, and
   the one the start's mark names, where that is another. Then the
   quest is shared with `handover`, as `mycelium share
   --scratch handover` does; to a worker, as `--to` with `--write`
   does, giving it that quest to write as well as read, and to read
   the README alone of each quest above it as any gift to write
   does, since the session arriving there writes the quest it came
   with: its journal, what it attaches. Where the worker was given
   nothing of the quest before, the gift is the carry's own until the
   step is done. Its mark under `given` is the one a gift to write
   made by hand has, so every build serves it alike; that this one
   carry made it is noted beside the pair's other marks, under
   `siblings/MACHINE/QEST-.../carrys-gift`. A step whose wait for the
   done files fails takes its own gift back, keeping no time as a
   person's taking back does and leaving what a carry that comes from
   the worker marked, and says so in its line, or says that it stands
   and how a person takes it back where it couldn't be. What the
   worker holds by then stays there. A gift that stood before the
   carry is left, another carry's own among them, and so is one a
   person gave since, by sharing the quest with the worker in any
   way, each of which ends the note. Once the step is done, and
   before any start is asked, the carry ends the note itself, since a
   session started there writes the quest; where it can't, or where
   the worker is given the quest to write no longer, the step fails
   with nothing started and the gift is taken back as above. A carry
   that ended without doing either, as one killed while it waited,
   leaves its gift standing, and no later carry takes it up, since
   one that did might take it from under a session started there
   meanwhile. From then it stays given so until a
   person takes it back (`mycelium unshare QEST-... --from MACHINE`,
   which the carry names as it gives and which stops the machine
   reading the quest as well, or `mycelium share QEST-... --to
   MACHINE --wait --read`, which leaves it reading) or the quest
   ends: a lane on a made machine writes its own quest's record. So two
   workers may hold one quest to write at once, as where it is
   shared with the made machine a session is to move to while the made
   machine it is on writes it still, and that is meant. This machine
   takes each worker's writing by the copy that worker last said it held
   (A Shared Quest): where both wrote one file apart, the writing
   that comes second is merged with what stands here or put beside
   it, as any not built on the copy as it stands is, and neither
   is written over the other. A carry of
   the quest to that machine that runs beside such a `--read` may
   give the writing again after it: that share says so where the
   carry gave by the time it answers, and of one that gives after,
   the carry's own line is the only word. Where a link's look stops
   the sharing of a quest that ended, by a person's end or by what
   a worker wrote, the quest is then taken back from the worker
   that link serves and from each whose gift is no person's. Each
   other worker a person gave it, to read or to write, keeps it for
   its end alone until its own link takes it back (A Shared Quest),
   and the node's log names each, so one opened and shared again
   after that is served to no worker until it is given again.
   A mark that can't be taken away stands, and the log says whose
   and why: so does one in a worker's folder that is a link, which
   serving the worker follows and taking a gift away doesn't. It is
   tried once, as the sharing stops, and never again, so the same
   unshare, naming the worker, takes it once that is mended. An end
   no link's look has yet stopped takes nothing back, nor does one
   of a quest a person had unshared before it ended, nor one of a
   quest shared only for those under it where it stops for having
   none left there, nor did an end an older mycelium stopped. The
   session's
   leaving the
   worker takes nothing back, since its end can't be told from a
   link that dropped, nor does a carry that
   fails at a later step, and a carry made again leaves it given to
   write throughout. Of what the session writes there, the quest's
   record comes back as any worker's writing does (A Shared Quest);
   its scratch doesn't, but for the gates', lends' and outbox's
   files a worker sends, so nothing else it writes into the handover
   there is seen here until the person's own login here asks that
   worker to carry the quest back (the `carry` ask, The Daemon
   Interface). It is given once no file in the whole handover, links
   passed
   over unfollowed, is named as a secret is: `auth.json`, `.netrc`, a
   private ssh key, one ending `.pem`, `.key`, `.p12`, `.pfx` or
   `.tpm`, or one with the word `credentials` or `token` in its name
   that isn't a bundle, patch, log or done file. One that is refuses
   the carry, naming it. What a bundle or a log holds isn't read. The
   node logs each carried session started on a worker, naming it, its
   quest and the worker. A machine out of reach that no link has spoken
   of since its node began (`heard_this_run`), as after a restart, is
   refused, saying its sessions wait in the handover here; one whose
   link dropped after it spoke this run is shared as its link said, and
   what follows waits for the link's redial: its done files to be held,
   where the step waits for them, which fails with nothing started where
   the redial takes longer than that wait, and its start where that is
   asked first, as any start does. A node too old to say
   `heard_this_run` refuses every machine out of reach. One gone from
   the node's machines since the find is shared as one of the person's
   own, unscreened, but given nothing; a worker's link serves only the
   quests given to it, so a worker there is served none of it, says it
   holds no done file, and the step fails once its wait for them ends,
   with nothing started.
   Shared, the step waits until the machine says it holds the done file
   of each session, and of the quest's own work, as it stands here, and
   fails where it never does, with nothing started: its line names each
   done file owed, says the sessions wait in the handover here, that a
   carry made again goes on from what the machine holds by then, and how
   a person takes up here again a session that has ended here, in the
   harness's words. Where what the machine holds can't be told, as with
   a ledger that can't be read, the step waits likewise, and its failure
   says that and why, not that the machine holds none; where this
   machine's node stops meanwhile, it says that, and to carry again once
   the node is back. While it waits the step says which done files it
   waits for, and again each minute with how long it has waited. The
   wait is ten minutes, as long as an arrival
   waits for its done file, begun again while the quest's files are seen
   to cross, half an hour at most, so that a carry asked back still asks
   its starts within the hour they are let in. It is the step's own: but
   for what its looks take, it counts toward neither the time the
   sessions have to carry and to end nor the last step's five minutes
   and four hours. A machine that has said nothing of the quest holds
   none of it; a done file written again since this machine's ledger
   last looked at it is owed, and so is one the carry can't read as it
   reads one to start from. A machine isn't waited for where it and this
   one each declare themselves a worker and no provider's link reaches
   it, whichever made the other: by reading the link, such a machine
   that this one didn't make takes a handover only once it has let an
   arrival, and one this machine made is asked first as it was before
   any carry waited. Which a machine is, the step reads once, as it
   shares. Its starts are asked first, and where the last step's wait
   fails, or this machine's node stopping cuts it short, its failure
   names each done file the machine never said it holds among those of
   the starts not seen to run and the quest's own, as files an arrival
   there may lack, and so does a log line of the process that carries,
   the node's where the node does; where what it holds can't be told,
   both say that instead.
4. `start`: each carried session starts again on the machine, held:
   those told to carry first, then the quest's own, then those the find
   couldn't ask of, so a refusal the ask couldn't foresee meets no
   session this carry ended. Each starts as `mycelium start` starts one,
   running `pi-carry arrive QEST-... --from
   <this machine> --session <id>`, which waits for the handover, fetches
   or clones each tree at its path and places the session's file, and
   then `pi --session <id>` in the folder `pi-carry where QEST-...
   --from <this machine> --session <id>`
   prints: its own where a tree it brought
   holds it, else its quest's scratch, so it never starts in a folder of
   the person's that no tree brought. That folder is entered as it
   stands, never made. Pi starts with `PI_SANDBOX` set to what
   `pi-carry fence` prints from the done file, so it arrives in the
   fence it ran in. Where the node started it with a `PI_SANDBOX` of
   its own, the tighter of the two holds (strict over fence over any
   other), so a done file never loosens the fence it was placed in. It
   doesn't start where that fails, and starts as the node runs where
   an older done file names none. Its first prompt
   saying where it came from and telling it to carry on where it left
   off, so it never waits to be woken. The quest's own done
   file, `<quest>.done.json`, holds the trees no session held; it
   arrives the same way, but no pi starts for it and it isn't among the
   sessions said. Once each has started, `<session>.started` is written
   beside its done file, which stays for `pi-carry` there to read, and
   no carry takes a done file up again until it is written afresh, newer
   than its mark, so neither a later carry nor this one taken again
   starts a session twice. Two carries made at once would each read
   the same done file and start from it, so a carry holds every done
   file it gathered before it shares: the system's lock on the empty
   file `.<session>.carry-held` beside it, never taken away, and
   kept until the done file is marked started, since the mark then
   keeps every carry from it, or until the carry ends where it
   starts nothing of it. One another carry holds is left to that
   carry, as is one this machine's node holds as it brings its
   session back, and the handover is read again once held, so one
   started from meanwhile is left too. Where the one another holds
   is of a session this carry told, or is the quest's own in a carry
   of the whole quest, its `push` step fails saying so, naming a
   carry or the node as who may hold it, as it does where
   that second look leaves out a done file the carry counts on. The
   hold's file is opened to read alone, never through a link nor
   waiting on a pipe, a plain file of that one name, and is made
   readable by every account. The holds another has are asked for
   again for half a second across them all. A hold that can't be
   asked for is logged, and the carry goes on without it. The hold
   keeps out only who asks for it: a carry or a node of
   an older mycelium asks for none and reads no `.carry-back`. The
   mark holds a line each: the session's
   id, the machine it started on as the realm names it, and the hash
   of the done file as the carry read it here, before the handover
   crossed. The session there starts from the done file as it arrived,
   so where one is written afresh between the two, the mark names the
   one before it and not the one started from. Where the machine's
   name is empty, or holds a control character or whitespace at either
   end, or the carry read no done file of the session, the mark holds
   the session's id alone and says nothing of where; a mark an older
   mycelium made is that one line too. A done file is named for the
   session it says, and its mark is looked for at that name. One
   filed under another name than the session it says, or whose name
   holds a control character or is no one file's name, could be
   given no mark that stands for it, so it is passed over as the
   carry reads its handover and nothing of it starts. So is one that
   can't be read and one that holds no carry's done file, since
   anything writing in a handover can leave either there. Each is
   read once a look, opened never through a link and without waiting
   on a writer, and no more than 1 MiB of a file is read: a folder,
   a pipe or a link at a done file's name, and a file longer than
   that, are passed over the same, and none is waited on as it is
   read. The carry says each once, whatever its why becomes, naming
   it, escaped, and why, for as many as 16 of them, and what is
   beside it is carried as it would be. A session the carry told
   whose own done file is passed over so is waited on as one that
   hasn't written it, since the session may yet write it afresh over
   what an earlier carry left or what was read half written; a carry
   whose patience ends then says, beside which sessions didn't carry
   in time, why nothing starts from that file. A done file dated
   before the carry was ordered is waited on the same, as one an
   earlier carry left; a carry whose patience ends then says so of
   its session where that file is not yet started from, and that
   it may be this carry's where this machine's clock went back
   since: written after a clock was set back, the session's own
   done file is dated so. Where a node carried the carry on and
   that session rests on its machine, seen running nowhere, its
   done file not started from, the node tells whoever it tells of
   the failure how the file is dated and the call that starts the
   session, or, on a worker machine, that no call from another
   machine does yet while no other session of the quest runs or is
   parked there. Of one its sessions aren't judged for in time it
   tells nobody, and its log says so. At the carry's last
   look, taken once each session told has carried and, in a carry
   of the whole quest, `pi-carry` has carried what no session
   held, a done file passed over so fails the carry where the
   carry counts on it: that of a session it told, read while it
   was waited on, or, in a carry of the whole quest, the quest's
   own, which names the trees no session held. The carry would be
   said whole without
   them, so it stops, naming each and why, and what else was
   carried waits in the handover. A carry that isn't whole passes
   the quest's own over at every look, as a whole one does before
   its last, where `pi-carry` has yet to write it afresh; and a
   told session's done file that is in the handover no longer at
   the last look, or was marked started by another carry, fails
   none. A person's carry taken again after one that failed so
   tells no session that has ended here, so it passes that
   session's done file over as any other's and goes on without it.
   Whole again, it judges the quest's own again at its last look,
   and stops so again while that starts nothing. The failure says
   both. A carry an orchestrator or a session orders is refused
   when taken again once no session runs the quest here. A
   start that fails doesn't stop the others, since each session
   told has ended here: every one is asked, and the step fails
   naming those that didn't start, which stay in the handover.

   The start's command is these words, each in its place, and no
   other: `sh`, `-c`, the script that runs the steps above,
   `pi-carry`, the quest, this machine, the session's id (the quest's
   for its own done file), the first prompt, and then, only where an
   orchestrator ordered the carry, its address and its reason. The
   script reads those after it as `$0` to `$6`. The first prompt
   opens `[Automated message`, so it never reads as an option or as
   a file to its agent. A machine whose
   launcher makes an agent's session by a road of its own, as one
   whose sessions run as an account of their own may, can't leave the
   script to start pi within it: it reads the words by their place
   and runs the same steps where its sessions begin, `pi-carry
   arrive`, `where` and `fence` with the quest, `--from` the machine
   and `--session` the id (and `--by=` and `--why=` where ordered),
   then `pi --session <id>` told the first prompt, with
   `QUEST_WORKFLOW_AUTOLOAD_ID` naming the quest, and starts no pi
   where `arrive` fails, `where` prints no folder, or `fence` names a
   fence it can't give; for the quest's own done file it runs
   `arrive` alone. It never runs the script itself, so a start
   only shaped as an arrival runs nothing of its own there; a node
   takes a start for a carry's arrival only where it is these words
   exactly (The Socket).

   An arrival that lands parked is nine words, each in its place,
   and no other: `sh`, `-c`, the one line `exec pi-carry arrive "$1"
   --from "$2" --session "$3" --by="$4" --why="$5" --parked`,
   `pi-carry`, the hypha, this machine, the session's id, the
   address of who ordered the carry and its reason. No first prompt
   is among them, since no pi starts: `pi-carry arrive` lays the
   session where it lands and names its hold's next start, and the
   hold parks as it ends. Who ordered it and its reason are each
   said, within what a session's own arrival may say as its reason,
   and who is never the person, whose carry lands awake. A start of
   those words that says either out of those bounds, one with a
   word more or less, and one whose session is the hypha, whose own
   trees no pi starts for either way, is no arrival: a node judges
   it as any other start, and the end of a link between two
   siblings refuses it as no carried session's arrival word for
   word. It is asked under a name of its own, so it joins no
   waking arrival of the same session. Everywhere an arrival a
   carry was ordered for is judged, by who it says ordered it and
   why, a parked one is judged the same. A launcher that reads an
   arrival's words by their place reads these nine so too, and runs
   `pi-carry arrive` with `--parked` where its sessions begin; a
   machine says its launcher does by declaring `lands_parked` (The
   Socket), and is sent no such start where it doesn't, nor where
   the end of its link didn't say `lands_parked` in its hello (A
   Link): its session's arrival wakes, as above.

   A carry chooses between the two for each session it starts. It
   asks the parked arrival only where all of these hold: a cell or
   a node ordered the carry, the person's own asking of none; the
   done file is a session's, never the hypha's own; the carry's
   hands are a node's, and that node says the machine carried to
   lands a session parked; the session's done file says
   `"landsParked": true` at its top, a plain yes and no other word,
   read again from the handover and hashing as it did when the
   carry last read the handover, so one written anew since says
   nothing; and the nine words can say the order, as above. Short
   of any one, the session starts by the arrival that wakes it,
   which every machine takes. A done file says `landsParked` only
   where the harness that packed its session wrote it, of a session
   at rest with nothing to run where it lands until it is woken,
   and a done file from an older harness says nothing of it.

   A link to the machine may take another end's asks between that
   machine's word and the start, and that end answers the parked
   arrival `MACHINE's mycelium is too old to land a session parked`
   (A Link). Nothing of such a start crossed. The carry asks the
   arrival that wakes the session once, for the same done file, and
   goes on by its answer, and its log says `TO refused the start
   that lands SESSION parked as an end too old to land one, so it
   is asked by the start that wakes it:` with the refusal. No carry
   ends on that refusal. Any other refusal of the parked arrival,
   and a refusal of the waking one asked after it, fails the start
   as a refusal does.
5. `close`: the sessions here are seen to end.
6. `answer`: each session started is seen to run on the machine, its
   own record there reading `busy` or `idle`, since a start that landed
   holds only the arrival, which may still fail before pi takes the
   session up. One seen so on any look has run there, whatever a later
   look reads of it, and so has one parked there under the hold its
   start made, since only a pi that took the session up parks it; a
   park under another hold is left from before. Each is said in a
   line of its own on the look that first reads it so, in the order
   they were started: `ADDRESS read running on TO, by a presence its
   program there says it wrote at TIME`, or `read parked`, and one
   first read parked is said once more where a later look of the
   same wait reads it running. The line bears `sighting` besides, as
   below. The step fails naming
   each that doesn't, with the words that join its start to see why,
   and one whose record there reads `unreachable` as out of reach,
   whether it runs unknown, not ended; what started stays started.
   The carry looks at what its machine's node lists of those
   sessions: soon at first, each look twice as late as the one
   before, two seconds apart at the most. For as long as it waits
   it keeps a watch on that node's socket (The Socket), and the
   wait for the next look ends as the watch says a session it
   started runs, or is parked, on the machine it was started on;
   the look judges by what the node lists, as every look does.
   Where the socket serves no watch, or the watch ends, a session
   that comes up is found by the next look.
   Ahead of that wait, the carry asks this machine's node to send
   the parts of the scratch of each session started whose done file
   here names any (The Bulk Road), once the machine says it holds
   those done files, waited for on the step's own wait: that machine
   takes a part only under a done file it holds. The carry waits for
   no part, since the node sends by itself and the session's harness
   lays them once all have come, asked by the node of the machine
   they landed on as the last lands, or at the session's next turn
   (The Bulk Road). Once the sessions run it asks once
   how the parts fare and says so after how many run, each clause
   led by `; `: `the 2 parts of ADDRESS's scratch landed on TO`; `1
   of the 2 parts of ADDRESS's scratch landed on TO, and HERE's node
   goes on sending the rest`; or, of a part given up, which ends its
   send, `and the rest stays on HERE:` with the refusal quoted. A
   look that can't be made says `how the parts of ADDRESS's scratch
   fare can't be told:` with why. A session whose done file the
   machine never said it holds, or whose send the node takes none
   of, has none sent: `the parts of ADDRESS's scratch weren't sent
   to TO and stay on HERE:` with why. Each of the last three is a
   line of the carry's log too, and none fails the step. The carry
   asks for no part again: a node that goes on sending dials an
   ended stream again by the sending end's own bound (The Bulk Road;
   RETRIES.md, the row of a bulk stream's sending end). A part given
   up after that one look is said by no carry: the node answers it
   to a `BulkFared` asked of it, and the session's scratch stays
   unlaid where it went, whole only on the machine it left, until a
   send is asked again.

Each step prints `{"step", "state", "said"}` on a line as it begins
(`doing`) and ends (`done`, `skipped` or `failed`); a `share` that
failed because its wait for the machine it goes to ran out says where
that arose on that line besides, `"where": "there"` or `"where":
"here"`, the word the node keeps of such a failure, as below. A line
of `answer` that says a session was first seen where it went bears
`"sighting": {"session", "as", "presence_at"}` besides: the session's
id, `"parked"` or `"running"` as its record there read, and the time
the presence listed for it there says it was written at, the string
that presence holds under `at`, unchanged. That time is the word of
the session's program on the machine it landed on, by that machine's
clock, and is one write of that presence apart from the moment the
session came to read so; the carry's own clock and the landing node's
say nothing in it. `presence_at` is left out where the presence says
no `at` or one that reads as no RFC 3339 time. No other line bears
`sighting`, and a reader that knows nothing of it reads the line as
any other of a step that goes on. The
last line is
`{"step": "carried", "state": "done", "machine", "sessions"}`, each
session `{"address", "held", "attach"}`, with `skipped`, the addresses
of the sessions left where they are, where any were: the parked ones an
ordered carry passed over, or the others a session carrying itself left.
A session carrying itself ends instead at `push` once it is told, with
the last line `{"step": "handed", "state": "done", "machine",
"sessions": []}`, since it can't end while the command runs below it.

The person's own carry ends so too, each session named in `handed`,
where the node it tells says it carries that session's carry on
itself. A node says so only on a made machine, one that keeps a record
of the one that made it, and only of a carry bound for a made machine
beside it: one that machine named so (`sibling_named(to)`, the maker's
word that the machine was given a quest or reaches one), neither the
made machine itself nor its maker. The session is its quest's only one
standing on the made machine, in the quest the quests' record holds it
in or, where the made machine's node serves no such record, the one it
says it runs, with its own work alone. The node keeps the carry as the
person's, carries it on as it does a session's own, and starts the
session on the made machine beside naming nobody, as the person's carry
does. Where its node proves that nothing began there (`start-unsent`,
below), it runs the session again on the made machine it left, so a made
machine beside that refuses the arrival leaves it running where it was;
where a start's answer was lost or says anything else, the session may
have begun there and rests closed in its handover. No cell is
told how it ended, since none ordered it. The machine that asked the
made machine goes on telling of that carry, as the person's and not
left, for an hour from the made machine's answer, in its memory alone:
the made machine beside lets the arrival only by what its maker tells of
the carry then. A carry home, one bound for a machine the maker never
named, one of a quest with another session standing on the made machine,
and any asked on a made machine started as one no person works on, go as
before.

The machine that made both hears of a carry between two machines it
made from the one the session left, which tells it of the carries
that left it (see A Link), whether its node answered while the carry
was made or not. Each minute its node reads what the machines it made
told it so and, for each carry that left its teller for another
machine it made, gives that machine the quest as a carry it asks
itself gives it (A Node Tells a Session to Carry Itself, below):
where the
machine held nothing of the quest its mark in `given` is the carry's
own, as that ask writes it, a gift to read becomes a session marked
as the person's, and a machine that writes the quest already is left
as it is. So what the session writes of the quest's record where it
landed is taken home. A machine's word gives no more than that machine
holds. The quest is one this node's own marks say the teller was
given to write, whole or as a session. The teller is one this node's
own link let in as a worker, and the machine the session went to is
such a one or one its own book names for agents, whatever either
says of itself. The carry names its teller as `from`,
says its session left and refused nothing. A quest a person took back
from the machine the session went to stays taken back, however often
the carry is told, until a person gives it there by hand again. And
none is given where a carry this node asks would give none: on a
quest this machine doesn't share, or shares only for those under it,
or while its handover here names a secret. The node judges each told
carry again every minute by what it keeps then, so a quest the teller
is given after is given then. Its log says each gift, and how it is
taken back, and once each thing that withholds one. A made machine
gone before the one that made it hears it tells nothing itself. One
tells every link of a carry for a day, and the machine that made it
for as long as that machine has yet to hear it: a carry that left it
for a machine beside it, its session left and nothing refused, its
node lays apart as owed that machine once the carry's day ends
(`carries-owed-home.jsonl` in mycelium's own state, a told carry a
line, open to its account alone), and its end tells that machine
of it over each link to it, after the day's. The node reads the
carry as heard once the link it was told over has stood three
minutes past the telling, keeps that beside the carry's line in
its record (`{"heard": "<session>:<at>", "said"}`), and it is
told for a day more: a clock ends the telling only of a carry that
was heard. Heard is the
teller's own judgement, by what its end kept of the telling
(`carries-told-home.jsonl` beside it, `{"told": "<session>:<at>",
"link", "at"}` a line, the two times in milliseconds) and its
marks of that link, since no frame answers a telling: a machine
that keeps nothing of what it is told, as a node from before this
does and one that doesn't keep the teller as a machine it made,
reads as having heard. Of the carries a machine made to a machine
beside it and owes so, the newest 64 are looked at, their sessions
left or not, so the looks a minute at their handovers stay
bounded and what is told at once stays under a third of what a
machine may tell; an older one gives nothing. A trim of the record
(below) lets go of one ordered over a week back that is neither
its session's newest carry nor its newest from this machine, heard
or not. A machine that keeps no record of one that made it owes
nothing.

A made machine tells so too of a quest a sprout of its gave a made
machine beside it on its own word, for a lane begun there (A Shared
Quest), as the sprout asked (The Worker Socket, a sprout's `give`).
Once the lane's start is answered in any words but that nothing
started, and that machine is given the quest to write, its node
keeps a line in `carries-given.jsonl` beside `carries.jsonl`, as
`carries-asked.jsonl` is kept and let go: `at` when it was kept,
`sprout` the name the gift was noted under, where a carry's line
names its `session`, the `quest`, `from` this machine, `to` the
machine given, and `left` true. It tells each line that stands in
that file among its carries for a day from its `at`, the newest
alone of each machine and quest, so what a session begun under
the gift writes comes home; a line a node from before this kept,
of its asker's own quest, is told the same. The machine
that made both gives by it as by a carry that left its teller, under
the same marks, and its log says a sprout of it and the sprout's
name. Nothing that reads a carry by its session reads such a line,
and a node from before this gives by it as by a carry or drops it as
it drops a carry told.

So the word of a made machine that carries is kept where its session
went, for the machine that made the two to hear though the one that
carried is gone. To each machine it held to its name before that
machine said one, it says a key that only the two of them hold
(`SwearBy`, A Link). A made machine that carries
a session to one beside it swears that machine a line of the
carry under its key: the two machines, the quest, the session and
the time, and their hash (`Sworn`). The machine the session went to
keeps the line and tells it to the machine that made it, over its
own link: at the link's catch-up after it keeps one, and as each
link with that machine opens. Each minute that machine's node
reads the lines so told, and gives by one as it gives by the telling
of the machine the session left, by the same marks and no further.
It gives only where the hash holds under the key of the machine the
line names as left, and the machine the line names as gone to is the
one that told it, a worker by its own link. That key is of the
machine's name and of the way the newest make of that name in this
node's book booked it over, released or not. Where the book keeps no
make of that name, it is the key of the name alone, which that node
says a machine its own dial reached at a place that is the name. A
line is judged under one key and never under both, so a make that
books a name ends what a machine at a place that is that name swore
before it. So a made machine's
bare claim that a session came to it gives nothing, nor
does a line sworn of a carry to another machine or of another quest,
nor one under a key that node never said. A line told again gives
nothing more: a gift that stands is left, and a quest a person took
back from the machine the session went to stays taken back. The
machine the session left need answer no longer, since that node's
marks say what it was given, and a quest taken back from it gives
nothing by what it swore. KNOWN WRONG: a machine that takes again a
name no make booked, at a place that is the name, is said the key of
the one before it, so what that one swore gives still, until the
quest is taken back from that name or a make books it, and under a
provider that gives no name twice it never comes about; a name the
book keeps a make of, reached later by a dial no make booked at a
place that is the name, is said the key of its name alone while its
lines are judged under the make's, so what it swears gives nothing
and what it tells of its own carries over its link gives still; a
line is held by those marks and
by no time, so one sworn long ago gives for as long as the marks
of the machine that swore it stand; whoever reads a made machine's
state as its account, a session with root there among them, holds
its key and can swear its lines; a made machine that was said no
key, as one made by a node from before the key, swears nothing; a
machine that lost its secret takes no line sworn under the old one;
a line a made machine swore gives nothing once its name is made
again by another program or at another place, and where two makes of
one name stand only the newer's lines give; a machine made again
under a name by the same program at the same place is said the key
of the one before it, so what that one swore gives still; a make
whose line the book cut short is read past, so a sworn line gives
under the key of the make of that name before it; a line sworn under
the key that a node from before a make's key took in its way said
for a name alone gives nothing, and no node says that key;
and a made machine beside another, which a pinned key
proved, can fill 32 of the 64 lines that other keeps for as long as
it says them again, and two can fill all 64, so the lines of a third
are dropped.

A step that fails says why, the
command exits non-zero, and nothing after it runs; what was done stays
done, since each step before `answer` can be taken again. Where
`pi-carry` fails, its why is cut to fit a line, so the carry keeps all
it printed and all its errors, whole and as written, in
`pi-carry.failed.txt` in the handover, replaced by the next such
failure there, and the why ends by naming that file, or by saying
that it couldn't be kept and why. A carry that
fails at `answer` has nothing left to carry: its sessions here have
ended and each start there is marked started. A session it names may
still come up there; the words the step named join its start to see
why it hasn't. Its failed line is the one to trust: a carry asked
again after it starts only the quest's trees there and ends `carried`
with no sessions, which is no word that they run there, so `mycelium
sessions` there is where to look. It waits 15 minutes in all for the
sessions to carry and then to end, or an hour for a carry the node
carries on itself, and then 5 minutes of its own for them to run
there, whatever the steps before spent. Those 5 minutes begin again
whenever the quest is seen to move toward the other machine: fewer of
its files owed there than at any look before, or a file crossing in
pieces asked for further, which the node keeps in memory as its links
send each piece, so a command's own carry sees files land whole only.
A file asked for again from its start, short of where it had got,
crosses again, and each piece after is seen to move, twice at one
length since it last crossed whole and no more: an end that asks a
file from its start a third time moves nothing until it passes where
the file had got. It crossed whole once each piece up to its end was
asked from no further than the one before ended, so its last piece
asked alone, or no bytes at its end, gives neither of the two back.
Those 5
minutes begin again only while a start may still come up: once each
start not seen to run has a pi that ended there, nothing that crosses
is waited for, and the step fails when the minutes it has left run
out, saying it ended.
A carry the node carries on asks as it waits: of each start unseen
whose pi hasn't ended there, it asks the node of that machine whether
the arrival began no session there (`"Unbegun"`, The Socket), by the
session and the hold its start was answered with. It asks no sooner
than 10 seconds after those minutes began or the last such ask was
answered, and once more as they run out. An arrival that refuses what
it was handed ends within seconds, and its session runs on neither
machine for as long as it is waited for. So where that node says yes
of any, the step fails at once, whatever else still arrives. Its line
says of each such session `NAME started on THERE, but THERE's node
says its arrival there began no session, so this wait is over; HERE's
node starts it on HERE again once THERE's node says so to HERE's
node`, of each other start unseen what it says of one never seen to
run, and
`"where": "there"`. The carry starts nothing itself: the node asks
that machine after the carry as it keeps that failure, by no look, and
brings the session back on the yes that ask is given (below).
Where, as the minutes run out, that node's no says a hold of its own
that runs is that arrival's or names the session, the arrival still
runs: the 5 minutes begin again, and a `doing` line of `answer` says
`NAMES still arriving on THERE, as THERE's node says of its own holds,
so the wait to see each run there begins again`. It is that node's
reading of its own holds, never the arrival's words. Any other answer
as they run out, a parked hold, a refusal, a node too old for the
ask, no link or no answer, leaves the step to fail as it does, and so
does the four hours' end; while the minutes go on, each of those and
a hold that runs change nothing. A node that has stopped asks none,
and a command's own carry, which has no link to ask by, asks none.
Where that machine is one asked each start first, which takes the
quest's handover only once it let an arrival of the carry, an arrival
that still runs so may have nothing whole to begin from: the machine
has not said it holds the session's done file, and nothing of the
quest crossed for those 5 minutes. The carry then looks once more at
what runs there and, where that look reads and shows the session
neither running nor parked under its start's hold, asks that
machine's node to end the hold, as a start this node relayed
(`"End"`, A Link). Ended, the step fails, its line saying `NAME
started on THERE, but THERE never said it holds its done file and
nothing of QUEST crossed to it for the length of this wait, so its
arrival there had nothing whole to begin from and was ended at HERE's
asking; HERE's node starts it on HERE again once THERE's node says
that arrival began no session`, and the node asks after it as after
any carry failed at this step (below). Not ended, the 5 minutes begin
again as for any arrival that still runs, and the `doing` line ends
`; THERE hasn't said it holds the done file of NAME, but its arrival
there wasn't ended: WHY`. An arrival whose done file that machine
holds, or of which what it holds can't be told, is ended by no carry:
it is fetching its trees. A session that begins in the hold between
that last look and the end is ended with it, and rests closed on both
machines until a person opens it.
A `doing` line of `answer` says what has yet to cross, at most, at
first sight and no more than every half minute it moves, while a
start may still come up; the step fails after 5 minutes of nothing
moving, when those it had left run out with every start's pi ended,
or four hours from when it began however the quest moves, saying what
still had to cross.

A carry the node carries on has no command left to say how it ended,
so the node tells whoever ordered it, as a finding from
`mycelium@<machine>`, at the address its line keeps as who ordered
it, and at no other: a carry the person asked, and one the node made
to ease its machine, are ordered by no address. It says the step that
failed with that step's own `said`,
or that it went through, with how many sessions started and which were
passed over. A step's `said` may quote a session's own words, as a
refusal's reason is, so it is told with its control characters escaped
and its backslashes doubled, cut from the middle to 1000 characters.
One that went through is told only where the orderer was not among the
sessions carried, which know they arrived. A finding starts no turn.
Where it failed and a session it carried doesn't run here again, the
node tells the cell that started that session too, once, wherever it
runs, where the carry's line names one (`starter`) that is neither
who ordered the carry nor one of its sessions. The starter is this
node's reading of its book of starts as the carry was kept, never a
cell the carried session's presence names, so no session chooses
whom the node speaks to. So a session that asked its own carry, told
at an address it reads no more once closed, and one its node carried
to ease the machine, ordered by no address, each has the cell that
started it hear why it rests. The finding says it is told as the
cell that started the session, and the node knows no more of a cell
elsewhere than that. A session the person started has none, and
nobody more is told of it. It is said as the carry fails; a node
stopped between keeping the failure and telling of it tells once it
is started again, as below.

Where such a carry fails, the node keeps beside its line in
`carries.jsonl` a line of its own, `{"failed": "<session>:<at>",
"step", "said", "why"}`, naming the carry by its session and when it
was ordered, the step, when the node said so and why the step failed,
as the step said it, its first and last 2000 characters where it is
longer. It holds no `session`,
so a reader of any age takes it for no carry. It names the carry
the node carried on, never one of the same session ordered since.
Where the node can tell where the failure arose, the line says so
in a word of its own, `"where"`, written as the failure is raised
and never read out of what the step said: `"here"` for a start
this node refused before it said it to any machine, by the
person's stop of agents' starts or the limits pacing them;
`"unplaced"` for a start this node's placement answered nowhere,
which it answers for the one machine the carry named; and
`"there"` for a start refused where it went or on the way there,
for an arrival that machine's node answered began no session, and
for a share that machine never came to hold. A carry asks its
starts one after another, and where none began anywhere its line
says `"there"` once any was refused there, else `"here"` once this
node refused any, else `"unplaced"`; its quest's own trees, asked
of no machine once each start before them began nowhere, count as
those starts did. A share
is that machine's only where its word alone is lacking: this
machine read each done file still owed and its own ledger holds
each as read. Where it read nothing of one, or its ledger last
looked before the file was written again, the file is owed
whatever that machine holds, and the share arose `"here"`. The
carry's own failed line says the same word of a share whose wait
ran out, and of nothing else. Any other failure keeps none. Only
the node's look to ease its machine reads the word, as below. The
kept line's word
goes no further: no word left in a handover holds it, nothing told
to a cell does, and no carry the node shows a client. The carry's
own failed share line does go further: it is printed, its word
with it, to whoever ran `mycelium carry`, and the node's log holds
it of a carry the node carried on. A build before the word passes
it over, and a line with none reads as it did. A build that knows
`"here"` and `"there"` alone reads `"unplaced"` as a line with no
word, whose start holds the machine its carry named, which is what
the word means.
It keeps `asked` too: who asked the carry as the node judged them
while it ran, `{"by", "charged", "unfenced"}`, the person or an
agent and its fence, the session its starts count toward and the
sessions that showed it unfenced, each with its quest; the last two
only where there is one. No carry shown to a client holds it.

Once it has told whoever ordered the carry and whoever started its
session, or found nobody to tell, it keeps a second line of its
own, `{"told": "<session>:<at>", "said"}`. A node tells in the one
task that carried the carry on, which a stop of the node ends, so one
stopped between the two lines told nobody. At each look at its
carries a node tells of each carry from its machine, ordered within
the week or owed a start here whenever it was ordered (`held`,
`paced`, below), whose `failed` line holds `why` and has no `told` line,
unless this run of the node kept that `failed` line itself: whoever
ordered it, where that is a cell other than the session carried,
and the cell its line
names as the session's starter, each once, as a finding
that opens by saying the node was stopped before it told and tells
now that it runs again. Then it keeps the `told` line.

A carry is carried on from the memory of the run of the node that
told it, so a stop of the node before the carry's end leaves its
line with no `failed` line beside it. At each look, before it
tells, a node keeps a `failed` line for each such carry that it
carries on itself. The carry is the newest of a session from its
machine, ordered within the week; its line says a `run` other than
this run's and no `settle`; and its session wrote its done file
since the carry was ordered and is seen to run nowhere. A node
carries on a carry it made itself, to ease its machine or for a
program that asked it, whose line says `by` the node's own name,
and one a session asked of itself, whose line says `itself`,
`asker` its session and `by` its address. The step it keeps is the
one the handover says the stopped run had reached, by the marks
beside that done file written no earlier than it. With no `.going`
mark, nothing was shared for the carry and no start was asked:
`push`, and the session is brought back as below. With that mark
and no `.started` mark, a start may have been asked: `start`, and
the machine the carry went to is asked whether anything began, as
of any carry failed at that step. With a `.started` mark, that
machine answered the start, and the node keeps nothing. The line
keeps `asked` where the carry's own line says its session asked
the carry of itself: an agent in the fence that line keeps, the
strict one where it keeps none that reads, its starts counted
toward the session. A carry kept as failed so is then one left
untold, and its finding opens by saying the node was stopped as it
carried a carry on and kept no end of it. A session that has
written no done file is looked at again at each look until it has.
A carry a command carries on is left to that command, which
outlives the node: a start it asks later would run beside a
session brought back here. What it doesn't cure: the person's
carry of a session beside, which a node carries on, reads on its
line as a command's, so it is left as it stands; and a carry whose
start was answered and whose session never runs where it went
stands stuck.

Before it tells of one, the node started again does of it what it
does as a carry fails, below, off its loop, where the carry is one
it made itself to ease its machine: that carry's line says as whom
its session starts again, the node, as an agent in the fence the line
keeps, its starts counted toward the session. Of any other carry
who asked was judged while the carry ran, in the task the stop
ended, and the `failed` line keeps it as `asked`: the node starts
the session again as that asker, a cell's or the person's. The
record is the node's own, in its state folder, and is trusted as it
stands, so whoever can write there says as whom a session starts
again, but for this: an `asked` that would start a session looser
than the strict fence, the person's, an agent's in no fence or the
plain one, or any shown unfenced, is believed only where the record
is a plain file of the node's own account, no link, that no group
and no other may write, in a folder of that account's none of them
may write in. The node makes the record for its own account alone,
mode `0600`, whatever mask it runs under, and shuts one that others
may only read as it writes it again; one another account could
write it leaves as it stands, so it stays unbelieved.
That guards a machine whose sessions run as another
account than its node's; where they run as the node's own, the
fence over that folder is the guard. Each session it takes to
bring back the node says in its log as it takes it, with as whom:
one by a kept `asked`, and one of a carry it made itself, with the
fence that carry's line keeps, the one word there another hand
could have written, and when the line says it was carried on.
Where the line keeps no
`asked`, as one a node from before this kept, where what it keeps
doesn't read whole as the node writes it, or where it isn't
believed, the node brings no session back and
the finding says so, with which. Nor does it bring one back at a step
by which a start may have been asked where the carry went, nor
where the line names no quest or no session by a name of one. The
finding ends as one told when a carry fails does, with what the node
did here, or, where that is nothing, by saying that the session may
rest closed here. The starter hears nothing of a
session that runs here again. A `failed` line with no `why`, as a
node from before this kept, is told of by none. At most 16 are
told of at a look.

At its `push` or `share` step no start was asked on the machine the
carry went to, so nothing of it runs there, and the node brings its
sessions back. It writes `<session>.carry-failed.json` beside the
done file of each session in the handover that nothing has started
from, where its own record says so: that session's newest carry from
here is kept as failed at its `push` or `share` step, the done file
says the session left since that carry was ordered, the node sees
the session on no other machine, and no carry holds the done file,
since one that does starts it where it goes. Those are the sessions the
failed carry was told, and any at rest whose own earlier carry
failed so. A done file alone earns no word: its session's carry may
be on its way yet, about to start it where it goes, or may have
failed at its `start` step, by which it may run there. The word is
`{"session", "carry", "to", "step", "done", "at"}`, whole, written
aside and renamed, where `carry`, `to` and `step` are that session's
own carry's and `done` is the done file's `at` as the file writes
it. The harness, which refuses the log of a session it holds as
carried away, opens it on that word only where `done` is the `at` of
the done file beside it. A done file that says no `at` gets no word.
A carry takes away the word of each done file it holds, once it
holds it and before it shares, since it starts that file as it
stands, and the word would answer the file still once its session
ran where it went. It takes no other's: the word of a done file it
leaves to another carry, or to the node bringing that session back,
still says what is so. So a word that stands for a session as a
carry comes to start it was left since that carry took hold, by
another carry over the same done file that failed meanwhile: the
carry starts nothing of that session, and its `start` step fails
saying so. Then, for each session it was told
that left and has ended here, and for which it left the word, it
waits up to a minute, judging the sessions here anew as the wait
starts and once more before it believes what it sees. Where the
session runs here again by then, the node starts nothing. Where no
hold here names it, the node starts it held, as `pi --session <id>`
in the realm's agent, asked as who asked the carry is judged, so it
is counted and placed as that start is; unless by then the session
is seen on another machine or a start was made from its done file,
as a carry the person made meanwhile does, or the sessions here
couldn't be judged anew, so whether it runs is unknown: then nothing
is started. Seen on another machine or started from, the session
has its word taken back, which would answer its done file still.
And where the word itself is gone by then, a carry took it once it
held the done file, and starts that file where it goes or fails
saying so, so nothing is started either. The node writes its word
holding the done file as a carry does, looking once it holds that
nothing has started from it, and for a session it brings back it
keeps that hold through its wait and until its start is answered,
so no carry takes the done file or its word between the two, and
the word, its looks at the done file and that start are one act;
what it sees of other machines is as its sessions were last judged.
A carry made meanwhile leaves that session to the node, and fails at
its push where it was told that session. One at rest that the node
only leaves its word for is let go once the word stands. The node
asks for the hold for five seconds for each session, where a carry
asks for half of one, and where it can't be asked for at all the
log says so and the node goes on without it, as a carry does, then
asks once more as its wait ends: where another carry holds the done
file by then, nothing is started and the word is taken back. Where
another holds the done file though the node asked that long, it
looks in the system's list of locks, `/proc/locks`, for the process
that holds the hold's file, and says it in its log with the name
its program runs under. Every carry is a program of mycelium's
name, the node itself or a command a person typed, so a done file
held by any other program is held by no carry, and the node goes on
without the hold, as where it can't be asked for. One held by the
node itself, by a program whose name holds mycelium's or is the one
the node's own process runs under, however it is installed, or by
one whose name can't be read is left as a carry's, as is one the
list names no holder of, or where there is no list, as on a Mac.
The name is the process's own word, so one that runs under
mycelium's name keeps that session from coming back for as long as
it holds on. Once
its start is answered the node
writes `<session>.carry-back` beside the done file, the session's
id and this machine on a line each; where the session runs here
again by its own holder, it writes it holding the done file, and
only where the word still names the `at` of the done file that
stands. A carry reads that mark as it reads `<session>.started`
while it is dated within five minutes of now, before or after: none
starts from that done file meanwhile unless it is written afresh.
The start may open nothing, and the node sees no more of it: the
harness sets the done file aside as the session's log opens, so one
that stands past those minutes is taken as never opened from, and a
carry taken again starts it as any. Where a harness sets it aside
later than that, or not at all, as for a session left open and not
yet asked anything, a carry of all that rests starts that session
where it goes though it runs here, as every such carry did before
the mark. That start declares at least the fence
the session ran
in here, which the carry's line keeps as `ran` beside the `fence`
the start of its arrival would declare, a made machine's floor and the
agent fence where no person works among what raises that one. It is
raised by what the session was seen in or claimed since, is the line's
`fence` where the line keeps no `ran`, and strict where none can be
read. Where the session ran in a fence, the start is judged an
agent's in that fence, shown unfenced by nothing, whoever asked the
carry, since the node fences no start of the person's own and
starts an agent shown unfenced in no fence: it comes back no looser
than it ran, and not at all where this machine can't run that fence.
It begins in the folder the session ran in here, which the carry's
line keeps as `folder` as its presence said it while it ran: a full
path as it is, one under home as one within it, and none where the
line keeps none or the name climbs with `..`. pi runs a session in
the folder it was made in and asks, of one opened from another,
whether to fork it, which nobody is there to answer.
Where the folder is gone by then, a lane's removed since, the
session is still brought back, at home as before, and the node's
log says so once, as `<machine> has no folder <folder>, which the
carry's line of the session "<id>" keeps as where it ran, so it is
brought back at home, where its agent may ask of nobody whether to
fork it`: a session standing dark there is found by that line.
Where a hold on that machine still names it, nothing is started and
nothing tried again. A session
back here is asked once, as a question from `mycelium@<machine>`,
which starts its turn: that its carry failed at that step and why, to
go on here, and
to carry again only once what the step said is mended. An answer to
it goes to the node's name, which reads none, and a node started
again asks nothing. Whoever ordered the carry, where that is not the
session asked, is told as a finding what came of each: that it runs
here again, or why it doesn't, with the hold that still names it.

At its `start`, `close` or `answer` step a start may have been asked
there, so the node starts nothing here, and says so to whoever
ordered it and in its log, with the step. One that failed at
`start` or `answer` it asks after, below.

One `start` step began none. Where every start the carry asked
began nowhere, nothing of the carry runs where it went. A start
began nowhere by one of six readings and no other. This node's own
placement answered it `nowhere`: so it is when the machine it goes
to was stopped after the share. No link took the ask. The end of
the link it went to refused it in words that open
`nothing started: `, which an end says only of an ask it refused
before it handed its node anything; this node's own end hands those
words on so only from an end that said `seats`, and words them
otherwise from any other. Or that machine's node refused it before
it began it, in the words a start past room is placed elsewhere on:
it takes none now, or lacks what would begin one. By then its end
had marked the quest's handover as taken from this machine, which
lets that end take what this machine holds under its own folder of
that handover and nothing more, and stands until a person takes the
quest back there. This machine's own node refused it as it admitted
it, before it placed it anywhere: for the person's stop of agents'
starts, or where whether that stop stands can't be told, or by the
limits pacing agents. Or it is the start of the quest's own trees,
which a whole carry asks after those of the sessions it told, and
each start the carry asked before it began nowhere: the node asks
it of no machine, since trees laid alone where the carry went
would be a start of it begun there. The node keeps that
failure by a step of its own, `start-unsent`, and does of it what it
does at a `push` or `share` step, the word saying
`"step": "start-unsent"`. A cell is told the carry's own `start`
step. A start answered otherwise, one whose answer was lost once a
link took it, and one asked again under a name an earlier ask went
out by unanswered each prove nothing, and one such leaves the
carry failed at `start`: a guess there could start a session
twice. So does a start this machine's own links asked a second
time, of a link that took over from one that dropped the first
unanswered, and that was refused then: the link that dropped had
taken the first and may have handed it on, so it is told as an
ask that went and has no answer, with the refusal's words in it,
and never as that refusal, whatever those words are. A name an
ask went out by unanswered stays so: a node keeps in its record of
carries that a start of a carry it carries on went to a link under
that name and was never answered (`unanswered`), so a start asked
under it by a carry that began before the line was said counts as
gone to a link, past the hour the node's memory holds the name,
whatever it is answered and wherever it is refused. That is a
carry told beside the one that asked: of the same session before
it left, or a whole one of the same quest, for its own trees'
start. A
carry that began after the line was said reads nothing in it: a
carry takes the done file of a session it was told only where
that reads as written since the carry began, so the line speaks
of a leaving before it, since which the session ran here again. A
whole carry takes the quest's own trees' done file wherever
nothing marks it started, whatever its age, so a line under the
trees' name may speak of the very file a later carry asks of.
That carry asks the trees' start again whether the line counts
or not, which no pi takes up. Passed over, the line leaves that
ask counted as begun nowhere where the node reads it so: where
the carry fails at its start with each of its starts counted so
and none counted as gone to a link, the node keeps the failure
as `start-unsent` and does of it what that step has it do,
though the first ask may have laid the trees on that machine.
Both times compared are the node's own clock. One set back
between a carry's beginning and a line said beside it, so far
that the line's time reads before that beginning, leaves the
line unread, so a session may run here again that the first ask
began there; one set back after a line was said lets it count
for a carry begun before the clock passes the line's time
again, so a session that could have run here again stays closed.
Inside the hour the node's memory holds the name, an
ask under it by the same asker for the same cell is one asked
again whichever carry asks it, and proves nothing either. Where
that record can't be read, a carry's start counts as
gone to a link as well. For some
hours of that day a line counted for a week whatever carry read
it, which kept a session that had run here again from being
brought back. A node stopped while its first ask is out keeps no
such line. A harness
that doesn't know the step
refuses the session's log as carried away, so the node starts such a
session only where its carry's line keeps `start-unsent` among
`carryFailedSteps`: the steps the session's presence said its
harness believes, which the node keeps on the line as it judges the
carry, while the session runs, since a hosted session's presence is
forgotten as it closes. It keeps of them only the steps it writes
such a word at, each once, and nothing where the presence says no
list, so a session puts nothing else in the node's record by it.
Where it doesn't, the word stays for a harness that knows it,
nothing is started, and whoever ordered the carry and the
session's starter are told that nothing
started where it went, that it doesn't run again here, and why.

A carry that fails at its `answer` step had its session's start
answered as begun where it went, and never saw the session run
there. The arrival may have begun none: its program may have
refused what it was handed and ended. The node that carried it on
starts nothing on a guess, and asks. As each start of a carry's
session is answered, it keeps beside the carry's line a line of its
own, `{"started": "<session>:<at>", "there", "said"}`, `there`
being the hold the start was answered with; it holds no `session`,
so a reader of any age takes it for no carry. At each look at the
carries it ordered, it asks the node of the machine a carry went to
whether the arrival began no session there (`"Unbegun"`, The
Socket), by the session and that hold where it kept one: of the
newest carry of each session, ordered from here within a day, that
stands failed at `answer` or at `start`, whose session neither
stands nor is held
here, and which no other machine says lives or said so since this
node started: a session that lived somewhere began there, and the
machine it ran on says nothing of it while it is carried on, so a
carry asked after then would start it a second time. A carry that
failed at `start` had a start asked whose answer never came, as
where the link dropped before it: it is asked after by its session
alone, and only once the ninety seconds a carry's start is waited
on have passed since the node kept the failure. Until then the end
of a link may hold that start for a node that is away and hand it
on, and a yes before that would be followed by the session
beginning there. It asks one
carry of a machine
at a look and four at the most, and a carry not answered yes waits
a minute before it is asked after again, doubled each time to a
quarter hour, for as long as the node runs. Between two looks the
asking is woken as the wait of such a start ends, and as a link
takes the asks of a machine a carry was asked after with none to
reach it: that carry is asked after then, whatever is left of its
wait, and no other, one of a machine and four at the most as at a
look. It is woken too as the node keeps a carry failed at `answer`
whose line says `"where": "there"`: that carry's own wait was told
that an arrival began no session, so it is asked after then, by the
same bounds, or, where a look's asks are out still, as those come
in. A refusal, a node too
old for the ask, no link and no answer are each no yes: the session
rests closed as it did, and the log says once an ask what came
back. On that node's yes alone, this node marks beside the
session's done file that the start marked there began nothing:
`<session>.unbegun`, the session's id and that machine on a line
each, written only where `<session>.started` names that machine,
since the yes is of that one start. A carry that failed at `start`
with no `.started` beside its done file is marked by nothing: no
carry reads that done file as started from. A carry reads a done
file whose
`.started` is no younger than that mark as not started from; the
`.started` stays, so a carry taken later names its start otherwise
than the one that began nothing, and one written after the mark
says the session left again. Then the node keeps a second `failed`
line of the carry, its step `start-unsent` and its `asked` the
first's, and does of it what it does of a start that began nowhere,
above: the word, the session started again here as who asked the
carry, and whoever ordered it told, in a finding that opens
`MACHINE's node answered that the arrival of ADDRESS began no
session there, after its carry was kept as failed at its STEP
step.`, STEP being `answer` or `start`. Then it keeps a `told`
line. Where the mark or the line
can't be kept, nothing is started and the carry is asked after
again. A node stopped between that `failed` line and the start does
it at its next look: a `failed` line kept after the `told` line of
an earlier one is untold. What it doesn't cure: a session that was
present where it went since its arrival's start was asked there,
however briefly, or that the machine it went to carried on from
there since, is never run again here by it. A session that stood
there before, left and is carried back is no such one: what that
machine keeps of the earlier stay was last said before the start
was asked, and says nothing of the arrival. A carry asked after
by its session alone, one that failed at `start`, names no start
to read them by: whatever that machine keeps of the session's
presence refuses it, whenever it was kept, and so does a carry on from
there within the day. And a machine whose clock was set back
between the start being asked and what its session next said
takes that session for the earlier stay (The Socket). And an
asked node from before a start in hand was read
(The Socket) may say none began of a start it took 65 seconds or
more before, where no hold stands of it yet: the session then
runs on both machines.

A failed step's own words, and why a session doesn't run again, end
in a full stop as a finding says them: where they end in none, one
is added, so what the node says after them is a sentence of its own.
A stop inside a quote or a bracket they close with counts as theirs.

A session told to carry whose done file in the handover says a time
before the carry began, as one a failed carry left, is waited on as
one that hasn't carried yet, since it writes that file afresh.

A line that finishes a step says how long it took as `ms`, from the
first line that said it was begun, and the last line says how long the
whole carry took here as `ms` and each step's as `steps`, each
`{"step", "ms"}`.

### How Long Each Act Took

Each carry, resume and fork finished on a machine, or failed, and
each start or stop of a machine an armed node asked of its provider,
is kept
as a JSON line in `timings/<date>.jsonl` in mycelium's folder, a file
for each day of the machine's calendar: `{"at", "act", "subject",
"from", "to", "failed", "ms", "steps"}`, with `act` one of `carry`,
`resume`, `fork`, `handover`, `arrive`, `start` and `stop`, `subject`
the quest's or the session's id, or the machine's name, and never
words of its own, `to` only where the act
went to another machine, `failed` only where it failed, naming the step
it went no further than, and `steps` each `{"step", "ms"}` in the order
they finished. Each line is appended in one write, so lines kept at
once never interleave.

- `carry`: kept by the command that carried, or by the node for a carry
  handed to it, timed from when it was told; its steps are the carry's,
  and a step said only as it ended is timed from the step before it.
  The command's last line names in `handed` each session the node
  carries on, where any were, the whole carry or some of it, and the
  command then keeps none, so each carry is kept once.
- `resume`: kept by a holder each time a parked session it holds is
  woken (never when it starts again by itself or restarts), or one
  waiting its turn is given it, as `turn` (the wait for
  the node's turn, at a first start or once a wake file or a steer
  woke it, where it asks for one), `start` (until its program
  runs) and `drawn` (until the program first draws, failing there when
  it doesn't within two minutes); `ms` is their sum. Its subject is the
  session the program resumes, or the hold's id where it names none.
- `fork`: kept by the node that forked, as `copied` (the source's log
  copied), `spawned` (the new session's start answered) and `present`
  (until the new session's presence is held); its subject is the new
  session's id.
- `handover` and `arrive`: kept by `pi-carry` as it packs a session's
  work and lays it down again, in the same form. A line stays with
  the machine and the account that kept it, so each is also said in
  a file a node reads: a done file's `timed` is
  `{"handover": {"ms", "steps", "failed"}}`, the packing up to that
  file's writing, and the word an arrival on a worker leaves in its
  quest's outbox as `<session>.arrival.json` holds, whole or not,
  `timed` as `{"arrive": {"ms", "steps", "failed"}}`. Each is in
  whole milliseconds, with `failed` only where it failed and at most
  100 steps, any more summed as one step `cut`. Neither file is
  judged by the key: one without it is read as it was, and a node
  from before this reads past it. The first of an `arrive`'s steps
  is `loaded` (from the process's own start until its program is
  loaded and its timer begun), which `ms` counts as it does every
  step; a `pi-carry` from before the step says none, so its `ms` is
  that much shorter for the same arrival. A node from before the
  step reads a line with it as it reads any step: an `answer.loaded`
  appears among what `mycelium moves` says, and its `answer.pi`
  falls by as much.
- `start`: kept by the armed node that asked a stopped machine
  started, once, as the start ends; `from` is that node's machine and
  `to` and its subject the machine started. Its steps are `provider`
  (from the asking to its provider's call returning), `heard` (until
  the node holds the machine's own record, said now, of a boot it
  hadn't before), `ready` (until that record's room lacks nothing a
  session there would want), and `run` or `session` (until its queue
  first holds a run, or its node a session); `ms` is their sum. A run
  ends the line whatever the record says it lacks, with no `ready`
  where it came to none, since no lack keeps a run off a machine; a
  session ends it once the record lacks nothing. The node reads what
  it holds of the machine each second meanwhile, in one watch with an
  end: a machine that took no work ten minutes after it was ready is
  kept with the steps it reached, a step that didn't happen left out,
  and one neither ready nor at a run twenty minutes after its asking
  is kept as failed at `heard` or `ready`, the step it never reached.
  A start its provider refused is kept at once, failed at `provider`.
  A node that restarts meanwhile keeps no line of that start.
- `stop`: kept by the armed node that asked a machine stopped, as its
  provider's call returns, as the one step `provider`, failed there
  where its provider refused. A machine left up, whose provider was
  asked nothing, keeps none.

A carry its node carries on says more in its line. `by` is the
address that ordered it: a session's, or the node's own name,
`node@<machine>`, where a program asked the carry of it or it eased
its machine, so a carry software began is told from one a cell
asked. `sessions` says each session it carried: `{"session", "asked",
"told", "handover", "arrive"}`. `asked` is when the carry was asked,
before the session was told, as an RFC 3339 time to the millisecond.
`handover` is what
the session's done file says its handover took, under `timed`, as
`pi-carry` writes it: `{"ms", "steps", "failed"}`, the steps and
`failed` as a line's own. `told` is how many milliseconds after
`asked` that handover's packing began: the done file's `at` less the
handover's `ms`, less `asked`, all one machine's clock. `arrive` is
what the file the arrival sent home says it took, in the same form,
which only the machine that takes the landing machine's outbox holds:
the line of a machine another made never says it. Each is left out
where no file of this carry says it, and never said as zero: a done
file dated before `asked` is an earlier carry's, and so is an
arrival's file stamped more than a minute before it, the minute being
for two clocks. A session writes those files, so a step is kept only
by a name of at most 24 lowercase letters, digits and dashes, a
letter first, with whole milliseconds, and an act's first 101 steps
and no more. The carry's own `ms` runs from `asked` until each
session it started is seen running where it went, which is that
session's pi saying so to its node there. A reader that knows
neither key reads the line as before, and the command's own carry
says neither.

Four words more are said of a session only where they hold, and
never as null. `packed` is `"node"` where its node packed it at
rest (A Session at Rest Is Packed Where It Lies), read from its
done file's `"landsParked": true`, which only such a pack writes;
`told` is left out beside it, since the session was told nothing.
`lands_parked` is `true` where that holds and the node read the
machine carried to as one that lands a session parked: the shape
the node asked, whatever the session landed as. `seen` is `parked`
or `running`, what the carry first saw the session as where it
went, and `presence_at` is when the presence it read says it was
written, an RFC 3339 time on the clock of the machine it landed
on; both are the carry's own word, the `sighting` of a line it
says, `{"session", "as", "presence_at"}`. A sighting whose `as` is
neither word is none, and one whose `presence_at` reads as no time
leaves that out. Known wrong: `lands_parked` beside `seen:
"running"` is a landing that fell back to a pi, and the line says
no why.

A machine another made also lays that line in the quest's outbox, as
`handover/outbox/carried.jsonl`: the quest's last 8 carries from that
machine, a line each, the newest last, written whole over itself. It
is laid as the answer step begins, with the steps done by then, since
the sessions there have ended and the machine may be stopped, and
again as the carry ends, over that. Its maker takes it home as it
takes any outbox file, to `outbox.from-<machine>/` of the quest's
scratch, and reads it as that machine's claim. It is laid through no
link: where a folder from the quest's scratch down to the outbox is
one, nothing is laid and the node's log says so. Nothing waits for it
to be home, so a machine stopped in the second or two it takes to
cross keeps the line to itself.

An outbox comes home only of a quest the machine that made this one
began or was given, so a machine another made says what a carry took
where it tells of its carries too (A Link, `Carries`). Once its
timings keep the carry's line, the carry it tells of holds `timed`:
`{"ms", "steps", "failed", "asked", "told", "handover"}`, the first
three the line's own and the rest as the line's `sessions` say them
of that session, each left out where the line says none. The line of
a carry is the one its timings keep of that session going to that
machine, asked no later than the carry was ordered and ended no
sooner: so a carry on its way says no `timed`, except in one case.
The line of a carry that failed is kept only once its session is
brought back, so a carry of that session to the same machine,
ordered before then, says what the failed one took and where it
failed, until its own line is kept. A step is told by the rule a
line's are kept by, and `timed` comes to at most 768 bytes as JSON:
past that `handover` is left out, then `told`, then every step of the
carry's own but its last. The node tells of its carries again as
each carry it carried on ends, so what one took waits on no look of
the minute. A machine nothing made says no `timed`, and a node from
before the key reads past it and keeps the carry as it is told.

When a day's file is first written by mycelium, the files of days more
than 14 before it are let go. `mycelium timings`
says, over the last day (`--hours` for more), how many of each act there
were, how many failed, how long they took at the middle, the ninetieth
and the worst, the same for each step, and the slowest step.

`mycelium timings --moves` says the moves of those hours instead, a
move being one session carried from one machine to another, as the
machine that made the others holds them: the `carry` lines its own
timings keep, the newest 8 lines of each `carried.jsonl` in an
`outbox.from-<machine>/` of a quest's scratch, and the carries each
other machine's node told its own of, which its node keeps in
`claims/<machine>.carries` of its state. A line laid there is
that machine's claim: it is taken as from the machine its folder names
and of the quest whose scratch it came home to, whatever it says, and
a line that names a quest, a machine, a session or the step it failed
at by other than letters, digits, dots, dashes and underscores is no
line. Where its move went is that machine's word too, and the one
line is sent on, so it names that machine only where it is the one
that reads, or one its book (`made.jsonl`) says its realm's node made,
let go since or not; any other is said as `a machine it doesn't know`.
A line of its own timings names where its own node carried to. A line
stamped more than a minute ahead is of no hour yet. A carry that
failed at `find` is an order refused before a session was told of it:
it carried nothing, and is no move.

A carry a machine told of is that machine's claim as well. It is
taken as from the machine its file is named for and only where its
`from` says the same, of a quest it names by an id, `QEST-` or
`HYPH-`, a date and six capitals or digits, with its `session` and
its `to` in the letters a line's are held to; one that names no
`session`, or no `at` that reads, is no carry. One that says `timed`
with an `ms` and an `asked` that read is the line its node keeps:
it ended `ms` after `asked`, its steps and its handover are read as
a line's, and where its `failed` is no step's name it is no carry.
One that says no such `timed` is a move only where its `left` is
true and it says no `refused`: a move of the hour it was ordered in
whose end wasn't said, which took no time anyone said. A move is one
line however many say it. A told carry with `timed` is the move
another line says left the same machine as the same session, asked
at the same instant, and stands in its place only where that line
was laid as the answer step began; one with none is the move that
left so for the same machine, ordered between that move's asking and
its end.

A move took its carry's `ms`, said in seconds to a tenth. Its steps
are the carry's, two of them opened where a file says what filled
them: `push` as `push.told` and a `push.<step>` for each step of the
handover, and `answer` as an `answer.<step>` for each step of the
arrival and `answer.pi`, the pi's start: the close and the answer
less the arrival, which begins as its start is answered. The arrival
is read from the file the session sent home,
`<session>.arrival.json` in `outbox.from-<machine>/` of the machine it
went to, or from `arrivals/<session>.json` where it landed on the
machine that reads, and only one stamped from a minute before the
carry was asked until a minute after it ended. The file names no
carry, and a session carried to that machine again inside the minute
leaves the one file for both carries. The file is read as the
carry's whose time its stamp is nearest, among the carries the
machine that reads holds a line of, and as no other's; a carry whose
end wasn't said lies where it was asked. A move landed `whole`
where that file says `whole`, and of a scratch that it was laid with
nothing needed left; `short` where it says otherwise or says
`scratchLate`, a scratch laid only after; and `unknown` where it says
`arriving` or no file of this carry is there. Software began a move
whose line's `by` opens `node@`; any other was asked.

No file of an arrival comes home of a carry between two machines
this one made, of a quest one of them began. Such a carry, one a
machine told of, lands as the machine it went to said beside the
sworn line it tells this machine's node of it (`Sworn`, A Link):
`"landed": {"at", "whole"}`, the same reading of the same record,
which that node keeps in `landed-told/<machine>` of its state. A
file of an arrival names no carry, and whose it is goes by its
stamp alone; the word names its own carry, and is how the move
landed wherever it was said, whatever a file says. It is read only
from the file named for the machine the carry went to, of the carry
whose `from`, `to`, `quest`, `session` and `at` its entry says, the
first 200 entries of a file, and only one stamped from when the
carry was ordered until a minute after it ended. It is that
machine's bare claim, sworn by nobody, and nothing gives, lets go,
settles, counts or stops a machine by it. A move another line says
too lands by the word as well. Such a move reads `unknown` where
nothing said the word and no file says how, which is no fault of
the move:

- the machine it went to runs a node from before the key, or was
  gone before the catch-up after its record was written, a minute
  at the most;
- the machine it left kept no key to swear by, or no link to the
  machine it went to that a pinned key proved, so it swore no line;
- the machine it went to let the sworn line go for another: it keeps
  one line a quest of one machine, 32 of one machine and 64 of all,
  so of two carries of one quest between the same two machines the
  later one's line stands, and the earlier says how it landed only
  where its word was told first;
- the clock of the machine it left ran ahead of the other's by more
  than the carry took, so the record of its arrival reads as one
  written before it was ordered, an earlier carry's.

It prints one line, then a line a move, the oldest first, and nothing
where there were none:

```text
3 moves in the last hour, 2 begun by software and 1 asked: median
40.8 s, slowest 40.8 s (<quest> <from> to <to>, its answer.tree
21.9 s); 1 whole, 1 not, 1 not known
clock kind=move of=<session> at=<asked> whole=40.8
slowest=answer.tree:21.9 steps=find:0.0,push.told:1.9,... end=ok
by=software landed=whole
```

Each is one line, wrapped here. The middle and the slowest are of the
moves seen to run where they went; the first line ends `; N failed`
and `; N whose end wasn't said` where there were any, the second a
line laid as the answer step began with none after it, or a carry
told with no `timed`. In a move's line `whole` is how long the whole
of it took, left out where no line says, `end` is `ok`,
`failed:<step>` or `unsaid`, `by` is `software` or `asked`, and a
step that didn't happen is left out.

### A Worker Machine Asks for the Hour's Moves

`mycelium timings --moves` reads the folders of the account that runs
it, and a session on a worker machine runs as an account of its own,
whose folders hold none of them. So there, wherever it names no folder
with `--state`, the command asks the machine's node at the worker
socket it is told (The Worker Socket): `{"Moves": {"hours"}}`, the
one line of a connection of its own. That node asks the machine that
made it, over the link that reaches it (A Link, `Moves`), and
that machine's node reads its own folders as the command does there
and writes the lines itself, so a worker machine prints what the same
command prints on the machine that made it. The answer is `{"Ok":
{"Moves": {"by", "line"?, "moves", "left_out"?, "alone"?, "why"?}}}`:
`by` the machine whose node read them, `line` the one line, left out
where there were no moves, and `moves` a line a move, the oldest
first. It says 256 moves at most, the newest, and `left_out` how many
older ones it leaves out, which the one line counts too. The command
prints `line` and after it each of `moves` as its output and nothing
else there; of moves left out it says on its error stream `mycelium:
BY left the N oldest moves of these hours out of the lines above,
which its one line counts; ask for fewer hours to read each`.

Each node reads as it is asked and keeps, counts and reads nothing
for it between asks, and a worker machine's node asks only when a
session does. `hours` is from 1 to 336, the fourteen days timings
are kept, and any other is refused whole, never cut to fit: `HERE
says the moves of 1 to 336 hours, and was asked for N: ask for hours
within that`. An ask that says a word beside `hours` is refused,
since a later word would narrow what is read and a node that dropped
it would answer more than was asked.

The machine asked answers by what it reads itself. The asker is a
link's end. Where no person works on the machine, that is the end of
its link with `from`, proved as an asker that relays a start is, on
a machine whose sessions run as an account apart from its node's.
Where one does, sessions run as the node's own account and no claim
tells a link's end from them, so it is an asker the node judges the
person's, as a link's end is there and no agent's process is: what
hands up a worker machine's ask of a machine's starts is judged so
too. Any other is refused, ``HERE's node says the moves it holds only
to the end of its link with a machine it made, which this asker isn't
proved to be: run `mycelium timings --moves` on HERE``; a client, which
says no `from`, is refused in the same words. And its book
(`made.jsonl`) holds `from` standing, made by its realm's node or by
a make that names no realm, else ``HERE's book of the machines it
made holds none standing as "FROM", so it says its moves to none by
that name: run `mycelium timings --moves` on HERE``. The log says
nothing of a refusal, since whoever reaches the socket chooses how
often it asks; it says each ask it answers, `FROM's node asks of the
moves HERE holds over N hours: N said`.

Where the machine that made it can't be asked, the worker machine's
node answers the moves it holds itself, read as the command reads
them, with `"alone": true` and in `why` one sentence saying why.
The command prints those lines the same and says the sentence on its
error stream, `mycelium: WHY`, so such an hour never reads as one in
which nothing moved; and it ends well. The sentence opens `MAKER,
which made HERE,` and goes on `runs a node from before this ask`,
where that machine's node or a link to it doesn't know the ask;
`wasn't reached`, where no link reaches it or the link dropped before
it answered, the link's own word of which following; or `was asked
and answered nothing in 30 s`; after that `so these are the moves HERE's
own node holds and no other machine's`. Where the node can't tell
which machine made it, the sentence opens `HERE reads no machine as
the one that made it`. The machine that made a worker machine is the
one machine it asks, so while that machine is out of reach a worker
machine reads no other machine's moves.

Any other refusal fails the command, which prints no line: the worker
machine's node's own, as of a strict hold; one the machine that made
it said, passed on in its words; and an answer the node passes on to
no session (The Worker Socket). Of a node from before the ask the
command says `this machine's node is from before this ask of the
hour's moves, so none are printed; ask again once it runs a build
that takes the ask`, and of one that answers nothing in sixty seconds
that it didn't, and to ask again.

### A Node Tells a Session to Carry Itself

No session orders another's carry. A steer `{"act": "ordered-carry",
"to": <machine>, "why": <reason>}` is the line a node writes into a
session's inbox itself: of a session's carry of itself, of one a
program asks by its machine's unit, and of one the node makes to ease
its machine. Said at a node's socket, or to it across a link, it is
read as the act it is and refused, whoever says it and whatever any
record says of who orchestrates what: `a session carries only itself,
so ADDRESS is carried at no other session's order: tell it to carry
itself`. Nothing is written: no line in the inbox of the session it
names or of one it names `with`, and no carry kept. For each ask
that reads it, who asks is proved from the node's own record, never
from what a session says of itself:

- Who asks is the client's process, as the kernel names it: its line of
  parents is walked to the pi owning a session running here. A session
  writes its own presence, so its `owner` is believed only where records
  it doesn't write back it: the process `owner.pid` started at
  `owner.startTicks`, by the kernel's `stat`, and either pi's host keyed
  `owner.host` lists the session in its own record,
  `hosts/<pid>-<startTicks>.json` in pi's state, or no host holds it and
  the process is pi's own, with no other session claiming it. Either
  way, that process must hold the session's log open, as pi does each
  it owns: `<time>_<session>.jsonl` in a folder of pi's `sessions`, by
  the real path the kernel gives in `/proc/<pid>/fd`. The node reads
  4096 of the names there at most, in the kernel's order, so a
  process holding more files than that may hold its log among the
  names left unread and back no claim. Any process of
  the person's account may open that file, so this keeps one session
  from being taken for another by confusion, not by a helper set on
  it: the fence is the boundary against that. One filed
  under another session's id owns nothing, and two presences claiming
  one session refuse the carry outright.
  Where one pi hosts several sessions,
  the asker's own `PI_SESSION_ID`, read from its process, says which,
  and it must be one of them. Where the kernel counts no ticks, as on
  a Mac, the node asks the machine's own tools instead. An `owner` no
  host holds is believed there where `ps`, run from `/bin` in UTC and
  the C locale, lists `owner.pid` as started in the second
  `owner.startedAt` says, in milliseconds since 1970, and named `pi`
  whole; where no other such session claims that process; and where
  `lsof`, run from `/usr/sbin` and asked to look up no network name
  and no port's, and to warn of nothing (`-n -P -w`, the last
  changing nothing the node reads), names the session's log among
  the files it holds open. Each tool is given
  five seconds, and one still running then is killed: a
  `ps` that can't be run, ends badly or goes on past that refuses the
  ask, and an `lsof` that does backs no claim. A killed tool is
  waited on one second more to end, so one the kernel can't end, as
  on a mount that answers nothing, holds the ask that much longer
  for each tool it runs, an `lsof` for each claim it backs among
  them, and is then left where it is. The node counts each tool from
  before it starts until it was waited for and its output read to
  the end, a tool so left among them, `ps` and `lsof` each apart,
  and asks no more of one while 64 of it are counted. An ask that
  finds as many waits up to five seconds for a place, unless every
  one counted was left, so asks that come together take their
  turn; one given no place is not asked, and the log says so, once
  a minute at most: `this node asks no TOOL just now`, with how
  many are counted, how many of them were left, and the most. A
  tool not asked is the node's own lack: an `lsof` not asked backs
  no claim, and a `ps` not asked is read as the strictest fence
  wherever an asker is judged by a listing, each as one cut off
  is, but a `ps` not asked also refuses a steer said as the
  person's, which one cut off doesn't, as said below.
  An `owner` that names a
  host proves nothing there, since no host's record is read. This
  fences habit alone, as it does for a session no fence holds
  anywhere: on a Mac any process of the person's account that names
  itself `pi`, writes a presence for a session not standing and holds
  a log of that name open is taken as that session, in every ask this
  proof backs: a reopening that leaves its fence behind, a fork, a
  hold's end, a run's session, the reading of what
  that session's cell sensed, and a make's asker, the person's grant
  to that address included. No process shows a fence on a Mac: a
  sandbox profile is kept by all that runs below it, and no tool of
  the machine says a process has one. So a session's fence is told
  there from what the node knew as it started the session's hold,
  never from what a process or the session says: the holder's
  process, which the node's own start of it told; when that process
  started, in the words `ps -axo pid=,lstart=` gave of it in UTC
  and the C locale while the holder was still the node's unwaited
  child, so its id was no later process's; and the strictest of the
  fence the start was judged in, the one it declared and the one
  its command names in `PI_SANDBOX` after a leading `env`. They are
  kept in `holders-<realm>.json` beside `carries.jsonl`, in the
  node's own state. A holder whose start couldn't be listed is kept
  with no start where its hold was started in a fence, and then
  counts by its id alone: whatever holds that id, or runs below
  it, is told no looser than the hold's fence where a session
  claims it and as strict where none does, and the hold is
  forgotten at the next held start once no process holds the id;
  so is one in a file a node kept before it kept starts. One
  started in no fence with no start is no hold. A
  start that fences itself tighter where the node doesn't read it,
  as inside a script of its own or after an option of `env`
  (`env -i PI_SANDBOX=strict pi`), is kept by the node's looser
  word. None of it is read from the
  folder of holds, which a Mac keeps in its temporary folder, where
  a fenced command of the node's account may write. That such a
  command can't write the node's state is
  the harness's profile's to hold: a habit, as the proof above is.
  The session's process, proved as above, has its line of forebears
  read from `ps -axo pid=,ppid=`, ids alone and no name, asked
  twice, and the two must tell one line. A hold counts where the
  process on that line by its holder's id started when its holder
  did, word for word as `ps` lists starts now, and the strictest of
  those is the fence told. A session on no remembered holder's line
  is refused, never told unfenced: a pi started in a terminal, a
  hold a terminal started, one a node started before it kept this,
  or one whose holder ended and left it to the first process. So is
  each doubt: a `ps` that tells nothing, a line that isn't two
  numbers, a process listed twice or not at all, more than 64
  forebears, two listings that tell two lines, starts that can't be
  listed as an id and five words each or that leave out a holder
  the line held. A holder gone whose id a later process took is no
  hold of that process's line, unless it took the id in the second
  the holder started in. A start asked from below such a hold,
  where a session claims the asker, is judged no looser than the
  strictest hold on the asker's line, a doubt there read as strict.
  An asker no session claims is judged no looser
  than a hold on its line started in a fence, since only an agent's
  start is placed in one, and as strict where such a hold is told
  by its holder's id alone, since that id may be a later
  process's and the asker must be judged no looser than with no
  hold at all; a hold started in none adds nothing there, and
  neither does a doubt of a line the listings told: a process
  left out of one, the asker among them, two listings that tell
  two lines, a holder's start left out, more than 64 forebears.
  Nor do holds the node can't tell at all. A listing that isn't
  there does: never asked of `ps`, the node's count of them being
  full or no thread to read it started, or asked and telling
  nothing, it is read as strict, since a process of the account
  can fill the count, or starve `ps`, for one listing and not the
  next. So is the listing that tells which sessions claim the
  asker: never asked, or asked and telling nothing of the asker,
  as a `ps` that couldn't be started, ended badly, ran past its
  time or left the asker itself out does, an empty listing among
  them, the asker is judged under no fence, the strictest, and
  named as claimed by none, where it would otherwise be judged
  without the stricter word of a session above it. A listing that
  holds the asker and leaves a forebear out ends its line there,
  so a claim above the gap isn't read. Who reads a cell's tray is
  judged by the same listing: an asker whose line wasn't listed
  is never the person there, and what refuses it ends with why;
  no hold's fence is read for it, so an asker no session claims
  reads a tray as the names `ps` gives it and its forebears tell.
  The person's own ask is judged so too where that listing fails
  once, and an asker whose process is gone for good is told the
  same, though asking again mends nothing for it. Four refusals
  that name how an asker was judged, a relay's, a carry's, a
  lend's and a starter's end's, and the tray's, say which of the
  three made it strict and what mends it:
  ``this node asked no `ps` of the processes above it``, or
  ``this machine's `ps` listed nothing of the processes above it
  just now``, each with `asking again`, or `hold "ID" is
  remembered by its holder's process id N alone`, with that an
  ask from no process below that id isn't judged so. The first
  two are said of a holds' listing too, in the same words, though
  those speak of a session's claim. A refusal reached another
  way, a run's among them, says only how the asker was judged,
  and one made strict by a `ps` that failed where the asker's own
  name is read says no why. The node's log says why of each start
  asked of this node so judged, and of each look ahead of one, as
  often as its asker asks: `the asker of a start, process N, is
  judged a strictly fenced agent and claimed by no session`, and
  why. A start relayed from another node, and a fork, say no such
  line. A start nothing refuses is started strictly fenced, and
  only the log says why. A process whose parent ended hangs off the
  first process, on no holder's line, and is judged by what its session
  says, or as the person where none claims it. Where a Mac's pi
  lays its own profile round each command, the fence told is the
  one pi was told to keep, not one that holds pi. A hold is
  forgotten at the next held start after no process holds its
  holder's id and start. The look kept in `fences.json` and the
  word that an asker shows no fence read no hold, and tell nothing
  on a Mac still.
- Who orchestrates is kept by no node. The three asks of it are
  answered all the same, for a harness from before this that says
  them: to whoever asks, with nothing proved, read or written.
  `{"Orchestrates": {"heads", "quests"}}`, whatever it names or
  leaves out, and `{"Free": {"quest"}}` are answered
  `"Orchestrated"`, and `"Orchestrating"` is answered
  `{"Orchestrating": {}}`, as of a session that orchestrates none. A
  file `orchestrations.json` that a node from before this left in
  mycelium's folder is read by none and stands as it was left. The
  session's quest is the one whose `sessions` holds its id in the
  quests' record the node serves as `quest`. A presence's `quest`,
  `orchestratedBy` and a pi's `PI_QUEST` are claims and count for
  nothing.
- The ground it lands on is at least as firm: `to` is another of this
  realm's machines, in reach, whose `declared` `fence` runs sessions
  in the fence the carried session's presence names as its `fence`
  (`none`, `fence` or `strict`), and this machine's own declaration
  runs that fence too, with no door of it there wider than here: each
  of its `builders`, `forges` and `secrets` is one here's opens, or
  one here's fence `accepts` for `to` by name. A
  session that names no fence, or a machine that declares none for it,
  is refused, since where it lands can't be told. A refusal names the
  doors that are wider and the machine that judged, as `tern's
  strictly fenced session opens builders cloud, which skiff's
  doesn't`. The start that brings it back there is an agent's, the
  session's or the node's own, so
  each of `to`'s `fence` and `strict` fences it declares must declare
  its `runs` too, or the carry is refused before any session is told
  to carry and ends (The Socket). It is refused so too where `to`
  declares that the fence it would start in there `holds_no_agent`,
  since that start is the agent's and `to`'s node would refuse it
  once the session had ended here: the fence it runs in, and for a
  session unfenced, or whose fence can't be told, the agent fence
  too, which a machine whose sessions run as an account of their own
  raises it to. It is judged so in the session's fence, and besides
  in the stricter of that and the fence of the agent whose command
  asks the carry, the session's own, for the
  ground it lands on too, since that agent asks the start that brings
  it back, which starts no looser than its asker runs; an agent shown
  unfenced, whose start is let through in no fence of its own, adds
  none. A session not strictly fenced is refused besides where `to`
  doesn't say `arrives_as_declared` (The Socket) and its strict fence
  `holds_no_agent`, since its node may then start the arrival strict,
  as `tern doesn't say it keeps the fence a carried session ran in,
  or its node is too old to say, so it may start this one strictly
  fenced, and it declares that no agent's session starts strictly
  fenced there`. Where `to` says it, what an unfenced session meets
  there turns on whether a person works at `to`, which is read only
  as its node last said `attended` (The Socket). Where it says
  `true`, the session goes, since that person's link's end starts
  its arrival as theirs. Where it says `false`, a carry a node is
  asked to make has the arrival declare the agent fence, which that
  node keeps, and the session is judged, and its carry kept, as one
  running in that fence; a node easing itself passes `to` over for
  it, as `... so with no person working there it starts ...`.
  Nobody asked for the carry a node makes to ease itself, so that
  carry raises no arrival for who works at `to` either: where `to`
  came to say `false` only after the look that chose it, the carry
  is refused in the same words, with nothing kept. A made machine
  another's make booked, named in `agent-rooms`, still takes it in the
  agent fence, as it takes any session carried there; one the session's
  own make booked sets it no such floor, named in `agent-rooms` or
  not, for the node's own carry as for one that session asks (see
  A Machine Easing Itself). Where `to`
  doesn't say `attended`, as a node too old to or one whose
  link's end measures alone, it is read as neither and the session
  is refused, as `tern keeps only the fence a carried session's
  arrival declares, and this one's declares no agent fence, and tern
  doesn't say whether a person works there, or its node is too old
  to say, so it may start ...`. A session whose fence can't be told
  is refused there whoever works at `to`. A machine a person works at
  whose node is too old to say `arrives_as_declared` is refused a
  fenced session until it is updated.
  A node
  easing itself never chooses a machine refused for its fence's
  `runs`, the fence the session would start in or the strict one its
  node may raise it to, and passes over before any session only a
  machine no session, fenced or not, could be carried to. A
  worker is firm ground only where its `declared` says
  `takes_carries`, and never for a strict session, since a worker's
  strict fence is its own word, which no node holds it to.
  A carry doesn't count a machine in the cloud as a worker, paid for
  or not, where no provider's link lent it, it reaches no guarded
  network,
  and it stays more than 30 days: it is one of the person's own, and
  takes any carry, strict sessions too, under its own fences as the
  Mac does. A machine this node made leaves when its make ends, as
  the node's book says, whatever it declares.
- The machine it goes to refuses none of its starts outright. The
  start that brings a session back tolerates no taint, and placement
  refuses a machine carrying one whose effect is `never` whoever
  names it: one it declares, one its measures give, or one this node
  gives it, as from its maker's marks or the taints file, as this
  node holds that machine's facts when the carry is asked. Asked once
  the session had ended here, that start would begin nowhere. So a
  carry this node tells, a session's of itself, one
  a made machine's session asks of itself or one this node makes to ease
  its machine, is refused before the session is told, as `HARBOR isn't
  carried to tern, as the start that brings it back there would be
  refused: tern refuses: "not yet keyed"; HARBOR was told nothing and
  this node kept nothing of its carry, so it can be asked again once
  tern carries no taint that refuses it`. The taint's reason is another
  machine's words or a file's, so it is said on one line and
  between quotes, 200 characters of it at most inside them, with
  three dots after the closing quote where it was cut; a reason
  that is blank once laid on one line is said as `its taint "KEY"
  says no reason`. The refusal speaks of the one session it names:
  of a carry of several, one told before it stays told and kept.
  A taint that only would rather not refuses none.
- The fence it names is never looser than its process shows. The
  node reads the proved owner's process: `PI_SANDBOX` in the
  environment it began with (`strict` or `fence`), and, for a pi that
  owns its session alone, a `bwrap` running below it, which shows it
  fenced. Only a `bwrap` reached from the owner through `pi-spawner`,
  `bash` or `sh` alone counts, as the agent fence starts it; one a
  command starts, such as a test suite's, says nothing of the agent's
  fence. That chain is the fence's contract with the node: a fence
  that puts any other program before `bwrap` (`timeout`, `env`,
  `setsid`) reads its sessions unfenced, which costs placement, never
  containment. A presence naming a looser fence than that is
  refused, as `HARBOR says it runs unfenced, but its process shows it
  fenced, so where it may land can't be told`; one naming a stricter
  stands, since the strict fence leaves nothing lasting to show. A
  process that can't be read, one that ends while it is read, or an
  owner that can't be proved, is refused too. Where the kernel tells
  a process's children, what runs below it is read from each of its
  threads: they are listed until two listings running agree, four
  times at most, and each thread any listing named is read, within
  what the look may read in all, since the kernel may leave one out
  of a listing while an older one ends. A look that couldn't make one
  of those reads, otherwise than as the kernel answers for a thread
  or child gone, or that read as much as it may, can't say no `bwrap`
  runs below, though one it did read still counts. Where it found
  none and the session shows no fence otherwise, the fence it runs in
  can't be told, and it is refused as one that can't be read is,
  naming what couldn't be read first.
- A session a pi host runs shows the fence its host's record names for
  it, since the host's environment and commands are every session's:
  the `fence` (`none`, `fence` or `strict`) of its entry in the record's
  `sessions`, which the host rewrites as that session's fence changes.
  The record is read only where nothing but this account could have put
  it there: its folder reached through no link, this account's own and
  writable by no group or other account, and the record a plain file,
  opened without following a link, this account's and readable by it
  alone. Its `owner` must still name the host's process, by `pid` and
  `startTicks`, as it is read and after. A record failing any of that,
  naming no entry for the session, or naming another word, is refused,
  since the fence can't be told. The harness names a session's fence
  in the record only where no fenced command could have replaced the
  record, so one a command could have written names none, and reads
  as untold. It is never looser than its host's `PI_SANDBOX` either.
  At a carry, a `bwrap` below the host, reached so, shows it fenced too,
  unless another session the record names `fence` is proved on that
  host and explains it. The look kept in `fences.json`, below, leaves
  that out where the record names another session, since a sibling's
  `bwrap` can outlive its session, but weighs it where the record
  names this session alone.
- A pi that itself runs inside a fence shows it by its line, whatever
  its environment names, since the harness fences each command of a
  pi and never the pi: one a fenced session's command started, or a
  made machine's lane, may name no fence. So the node reads the owner's
  forebears up, 64 at most, as it reads an asker's. A `bwrap` among
  them with a session proved on a forebear shows the owner in a
  session's fence, the agent fence at least; a `bwrap` with no
  session above shows the strictest. An owner barred from gaining
  privileges where the node isn't (`NoNewPrivs`), or seeing other
  mounts than the node (`ns/mnt`), with no `bwrap` above it, was
  fenced by something no session's fence speaks for, and shows the
  strictest whatever stands above. With none of those marks it is
  held to the fence of the session proved on its forebear. Where
  that forebear is a pi host holding several sessions, a carry holds
  it to the strictest of them; the look kept in `fences.json` holds
  it to the loosest that could have started it, the loosest fenced
  one where a `bwrap` stands between them, since a sibling must
  never raise what is kept for good. A mark or a forebear that can't
  be read, or a session above whose fence can't be told, leaves the
  fence untold and a carry refused. So does a line deeper than 64,
  unless the owner shows a mark of its own, which reads the
  strictest. An owner whose own process names `strict` is strict
  whatever of its line can be read.
- A fence missing from what a process shows proves nothing: a
  `bwrap` lives only while a command it fences runs, and a session
  may switch its fence on after its pi began. So the node looks at
  its sessions' processes as their presences change, at most every
  two seconds, and keeps the strictest fence each was ever seen in as
  `fences.json` beside `carries.jsonl`, which no session lowers of
  itself: one seen in the agent fence by mistake is lowered only as
  the node is asked by an asker it shows unfenced (A Fence Lowered).
  A carry is judged by the strictest of what the presence names, what
  the process shows now and what was seen before, so a session once
  seen strict that later names a looser fence is refused. Where that
  file can't be read or kept, every ordered carry is refused. A
  session here seen fenced says so in its record as `fence_shown`.
- A start that is pi's bare resume of a session (`pi --session <id>`,
  at most with `--model`) declares at least the strictest fence that
  session was seen in here, and strict where `fences.json` can't be
  read, whoever asks. So a session brought back after a restart, as a
  Mac's are by its login agent, which declares no fence, resumes no
  looser than it ran.
- A strict session goes only between machines that each say their
  `system`: one that names none is a node from before this, and what
  can't be told can't be judged. Each system's strict fence reads
  and writes its own way: a Mac's reads more of the home folder than
  Linux's. Between two systems that differ, only the carry a node
  makes by itself, to ease its machine, takes a strict session
  across. Every carry asked is refused: the session's own, since a
  session that read a stranger's text may choose itself no fence
  that reads more, and one a program asks by its machine's unit with
  it: the judge refuses whatever is asked, so a way of asking it
  knows nothing of is shut too. The refusal ends on what works: ask
  the cell that started the session to start the work there, or the
  person where none did. Known wrong: under the node's own carry the
  session lands under the other system's own strict fence, and
  nothing weighs that difference.

A carry a node takes is told with `by` and `from` as the node proved
them, whatever the client gave, so none reads as the person's.
Before it reaches the inbox it is kept as a JSON line in
`carries.jsonl` in mycelium's folder: `at`, `by`, the `asker`'s
session, the carried `session`, its `address` and `quest`, the
machine it goes `from` and `to`, and `why`. Every record here is a
file the person's account writes, so it holds against a fenced
session only where the fence keeps it read-only. Beside the words
above, the line keeps
`carryFailedSteps`, which its session's presence said and the node
cut to the steps it knows, and what the node itself judged, each
said where it is read: `fence`, `ran` and `folder`, and `held` and
`starter` where the passages on those say each is kept; and `run`,
when the run of the node that kept it began, in milliseconds since
the epoch, which says which run of the node told the carry (The
Socket). The line kept as a carry of a session here is told says
it, a person's carry and one a made machine's session asked of itself
among them. The lines kept beside it by the carry's id, of how it fared,
say none, nor does the line kept by a start's name where a start went
unanswered, nor a line a build from before the word kept, nor the line a
node keeps of a carry it asked of another machine's sessions.

A node trims that record where it holds more than 10,000 lines: as the
node starts, and at a look whose own read of the record finds it so.
After a trim in a run of the node, a look of that run trims the record
again only once it holds 10,000 lines more than that trim left, so a
record whose every line stands is not written again at each look. A
trim keeps, whole and in the record's order, every line of a carry
ordered within the seven days settling looks back, of the newest carry
of each session and its newest from the node's own machine, and of a
failed carry still owed a start. A line kept beside a carry by that
carry's id stands with it and goes with it; a line that names no carry
of the record, as the one kept by a start's name, stands for seven days
from its `said`; a line that doesn't read goes. What stands is written
beside the record as `carries.jsonl.new` and moved into its place, under
the one lock every line kept is written under, so no line is kept into
a file moved away, and the record is shut to other accounts as it is
when a line is kept. The log says `this node's record of carries is
trimmed from N lines to M, K let go`. A trim that can't be made leaves
the record as it was: the log says once `this node's record of carries
couldn't be trimmed and stands as it was: WHY`, and no look of that run
of the node tries it again. What stands grows by one carry for each
session a node ever carried, and by nothing else.

The steer says too, as `takes`, what the machine it goes to takes:
the line that machine declares as `carry_takes` (The Socket), copied
as it is, or `"unsaid"` where it declares none, whatever the client
gave as it and in whatever shape. The line is that machine's word as
this node last kept it off the link that is that machine, so it may
be older than the machine's file: what a machine last declared
stands for up to ten minutes while its node declares nothing, and
the record a link keeps is a file a session of this account may
write. It is for the session's harness, which may refuse a machine
that would refuse its tree before anything is packed; an ordered
carry with no `takes` was written by a node from before the field.
Only an ordered carry carries `takes`, always as a string: a steer
of another act that names it is refused, so the person's `carry`
never says it. Every ordered carry a node tells a session says it,
asked, eased or a session's of itself.

The steer says too, as `bulk`, that this node sends the parts of the
session's scratch to the machine it goes to (The Bulk Road): `true`,
only where that machine declares `takes_bulk` (The Socket) and a way
this node keeps to it carries a bulk stream as the carry is judged,
and nothing otherwise: a `bulk` the client gave is dropped. It is
for the session's harness, which packs a scratch past one archive
in parts only where it reads it. An ordered carry with no `bulk`
was ordered by a node from before the field or by one that keeps no
such way, and goes with one archive. Only an ordered carry carries
`bulk`: on a steer of another act, and in any shape but `true`, it
is passed over and refuses nothing.

`mycelium carry QEST-... --to <machine> --why <reason>`, typed where
every session of the quest that runs or is parked is on one other
machine, or on this one where no session runs the command (no pi
names one in `PI_SESSION_ID`), runs no step: it asks this machine's
node the daemon's `carry` with that `why` (The Daemon Interface),
and the node judges who asks. A program on the machine that made
two machines for agents does so to have a session carried between
them, a program on a machine whose node empties another does so
to move that machine's sessions, and the unit a machine declares
to have its own carried off it. Typed so from the person's own
login it is the
person's carry, the reason unsaid; from an agent's, anywhere but between
two machines made for agents or off a machine that names this
machine's node as its emptier, it is refused as an agent's carry,
but for the one unit a machine declares its sessions leave by
(below).
Anywhere else, run from
one session to carry another, it takes the steps above with the
steer `ordered-carry` in place of `carry`. The node refuses that
steer (above), so the carry fails at the first session it tells:
`ADDRESS wasn't told: WHY`. Known wrong: the command refuses only
once the node has, where it could refuse before it asks. A blank
reason is refused, by
the command and by the node. A parked session
its quest's record doesn't hold alone,
as one no record holds, two hold, or another quest's does, is passed
over, never told, since the node would refuse its steer and so stop the
carry over a session asleep: it stays here, and `find` and the last
line name it.

Typed with `--stands SECONDS` beside `--why`, from 1 to 3600, the
carry is always its node's to ask, whoever runs the command, and
the order each session is told stands that long through a refusal
(The Daemon Interface, `carry` said with `stands`). The steer says
until when as `standsUntil`. A session that refuses it writes its
refusal as of any carry, keeps the order, and takes it up again at
its first look that finds nothing holding it, leaving its done file
beside the refusal: the done file is then the later word. The node
carrying it on waits the refusal out until ten minutes past the
time, which is how long a session that took the order up a moment
before its time may still be ending a turn, and fails the carry as
refused only then. A session whose harness is from before this
reads the order as spent, and the node waits its time for nothing.
`mycelium carry QEST-... --to <machine> --withdrawn`, typed with no
`--why`, takes that order back: this machine's node is asked the
daemon's `carry-withdrawn`, each session of the quest still running
where the order was told is told `ordered-carry-withdrawn` and keeps
the order no more, and the last line names those told, `{"step":
"withdrawn", "sessions": [ADDRESS, ...]}`. A session that already
left goes on, and so does one that took the order up before it read
the steer: its node carries it on. `--stands` is refused with `--itself`
or `--though-unshown`, and `--withdrawn` with `--why`, `--stands`,
`--itself` or `--though-unshown`.

A machine may declare one unit its sessions leave by (`leaves_by`,
The Socket). A program in that unit, typing the carry with `--why`
where the quest's sessions stand on that machine and `to` is a
machine made for agents, has that machine's own node carry them
together: the node tells each session an ordered carry under its
own name, `node@<machine>`, the reason opening `asked by <unit> on
<machine>:`, keeps each with `askedBy` in a line of its own, and
carries them on as one carry, answering step `handed` with each
address as a worker machine's node does where a program on its
maker asks. Every session of the quest there is judged first, with
nothing written, and one that stays keeps them all there, in its
own words; where one can't be told once another was, those told
are carried on and the answer says which went and which stays
(The Socket, `"CarryAsked"`).
Each session is judged as one a node tells to carry itself is, and
its quest holds a turn of the pair of machines as a carry between
two machines made for agents does. It stays, told nothing, where
its presence says the person wrote in it inside a day (`spoken_at`),
or says when in words that read as no time up to now; where it runs
strictly fenced; and where its presence says no fence the node
reads. One that says no time the person wrote in it is carried, and
the node's log says so. Any other unit's carry of it, any on a
machine that declares none, and any that would land a session on
the machine it is typed on, is refused as an agent's carry.

A cell carries a lane it sprouted on a machine beside its own
with `mycelium holds <id> carry --to <machine> --why <why>`, the
id its sprout was answered, from the hold it sprouted the lane
in. Its node holds the ask to the terms of that cell's end of the
lane and asks the machine the lane stands on (The Worker Socket,
`CarryStarted`), whose node carries the lane's hypha only where
its own book says the cell began every hold a session of it
stands in there: it tells each session an ordered carry under its
own name, the reason opening `asked by its starter <cell> on
<machine>:`, keeps each with `askedByStarter` in a line of its
own, and carries them on as one carry (The Socket,
`"CarryStart"`). It gives no machine the hypha: the lane lands
where its machine's maker gave the hypha, or where that machine
may carry it on its own word. `self`, and a hold on the cell's own
machine, are refused: a session carries itself with `--itself`.

The quests' records are read only for an ordered carry, which is
refused when they can't be. With no session of the quest here, or only
parked ones passed over, it is refused too: only a session's steer
proves who orchestrates it, so only the person carries what the quest
left. A session that won't go, as one holding a
lease, mid-push or mid-rebase, or with background work running, writes
`<session>.refused.json` in the handover folder, `{"session", "why",
"at"}` and nothing more, with `at` in RFC 3339 and `session` the one
the file is named for, and the carry fails at once with `<address>
refused its carry: <why>`, never waiting it out. The harness writes it
whole, beside the folder's files and renamed into place. Only a file
saying a time since this carry began counts, and only one changed
since then, or within two seconds before, is read: a file's change
time may be stamped behind the clock, so it tells only what an earlier
carry left. One changed earlier is passed over, read only to learn
whether one that named another session has mended, and one that can't
be read yet, or whose reading fails once it is open, is read again at
the next look, and so is one whose opening fails for another reason
than that no file is there: a node out of descriptors, an account
kept from the file, a disk that fails. An opening or a reading that
fails so says nothing of what its
session meant, and not that it meant nothing: the session refuses
nothing by it, the node says it once as it does a refusal it couldn't
tell and lets go of nothing it holds of the file, though once the file
reads and still can't be told it says that too, and a carry that
waits such a file out ends with `; whether <address> refused isn't
known: something stands at its refusal's name, and <why>` after whom
it says didn't carry in time.
One naming another session
than its file stops the carry, but for one changed within those two
seconds before that says a time before the carry began, which is an
earlier carry's whoever it names. It is opened as a done file is:
never through a link nor waiting on a pipe, so anything at its name
that is no file is as nothing there, and one longer than a done file
may be stops the carry unread, whatever time it would have said, the
error ending `move it out of the handover`. Whatever of a refusal is
its writer's words is quoted escaped and cut, a cut marked by `...`
after it: the session one naming another says and its file's own name
in 120 characters at most, and why it refused in 600. A file whose name
could be no session's id, as one holding a control character, is
nobody's refusal to the carry's command. The node says what it
couldn't tell of one session's refusal once, until that file reads
again as its own, unfinished or gone, whatever it names or holds
meanwhile. Each session it carried
starts with
`pi-carry
arrive ... --by=<address> --why=<reason>` after the person's arrival
words, each value joined to its option so a reason opening with a dash
is still the reason, `by` taken from the node's answer, never from the
command line or the session's done file, so it arrives saying who
carried it and why, never as the person.

The node that kept a carry serves it in the daemon interface as a
`carry` record for a day after it was kept, or after it settled, its
id the machine whose node kept it, the carried session's and `at`, as
`kestrel:s-harbour:2026-11-16T08:00:00Z`, holding `machine`, and `at`,
`by`, `session`, `address`, `quest`, `from`, `to` and, where the line
has one, `why`, as kept,
`settle` once it settled, and `state`, judged from what the node sees
itself, never from what a session or its orchestrator says: `refused`,
with `refused` saying why, once the session wrote a refusal
since; `arrived` once it runs on `to` as itself, and only then, as the
carry's answer judges it: seen ended on `to`, or with a session of its
quest running there under another id, the answer fails, so the carry
stands `carrying`, and `stuck` in time, saying which;
`back` once it runs here again after its done file was written since,
or, running nowhere, once a session of its quest runs here and none
runs on `to`; `failed`, with `failed` naming the step, where this
node carried it on, kept that it failed and sees its session on no
other machine, nor back here after leaving; `carrying`
once it is gone from here, by its presence ending or running somewhere
else; and `ordered` until then. A carry is said `failed` only on a
word: the refusal of the node it went to, the end of its arrival,
or its own wait running out. One kept as failed at `answer` whose
wait was cut short has had none, so while the node of `to`, asked
after it (`"Unbegun"`), answers that the hold its arrival started
in still runs there, it stands `carrying`, and `stuck` in time; by
that node's newest answer alone, which a node started again has
not until it has asked once. Whichever it stands, its session is
started here again only on that node's yes that none began. A
session of its quest counts only when it was begun since the carry
was kept, as its pi session's id, a
UUID of version 7 and of RFC 9562's variant, says, so a sibling
already running on either side says nothing. Its begun time is its
machine's clock and the carry's this one's, with no slack, since the
session a carry brings up begins minutes after it. One whose id says
nothing of when, or says it begins more than five minutes past this
node's clock, or any session of a carry naming no quest, never counts.
Where the session ran elsewhere and was let go, it ended there. A
carry with a line of `settles.jsonl`, of a settling or of an arrival
its node saw, stands `arrived` while its session runs nowhere or on
a third machine, as settling takes it, until it is seen back. An
`ordered` or `carrying`
carry kept half an hour ago or more stands `stuck` instead, with
`stuck` saying why: still running here, running on a machine other
than `to`, ended on `to`, its quest running on `to` under another
session, or neither it nor its quest seen on `to`. Stuck is for the
person alone: settling, and a session's end, judge a carry as it stands
however long it has taken. A session whose carry stands `failed` at
its `push` or `share` step is held as on its way no longer, so it may
be reopened here at once. Its `state`, `refused`, `stuck` and `failed`
are live. The chain and asker
stay in the file, which proves them. Each node serves the carries it
kept, and those each linked machine's node told of in a `Carries`
frame while a link carried it within the last day. Of those, `refused`
and `left` are as that node told them, since only its machine's
handover shows them, and where the session runs is as this node sees
it, so an arrival shows at once and a refusal within a minute. Once no
link has carried a machine for a day, what it told is let go.

A carried session leaves its worktrees on the machine it left, so that
machine's node lets them go once the carry is done with them: once a
carry it kept from here stands `arrived` and was kept more than a
day ago, it runs `pi-carry settle <quest> --session <session>`,
off its loop and in its own environment, saying in its log when that
takes over a minute and waiting on it, never ending one part way
itself. A service manager stopping the node ends it too, as it ends
what the node started; a node stopped alone leaves it running. A
carry whose session this node saw arrive stands `arrived` for
settling while its session runs nowhere or on a third machine, as
when it ended there or was carried on from there, until it is seen
back here. What a node saw goes with it as it stops, so the first
look that finds a carry `arrived` with no line of it in
`settles.jsonl` keeps one saying so (below). A node
started afresh has seen none arrive, but takes one with a line in
`settles.jsonl` as arrived until it sees its session back here, since
it stood `arrived` when that line was kept. It looks as presences
change and each minute, at the newest carry of each session kept
within the week; never at one standing `refused`, `ordered`,
`carrying` or `back`. Settling goes by the carried session
alone, never its quest, since another session of the quest on `to`
doesn't show the trees this one left were
taken. Settling lets go of each tree holding
nothing the carry didn't take, and otherwise keeps every one, saying
why. `pi-carry` itself settles nothing of a session its own session
record says runs here again, and keeps each tree the work broker's
record says a live session holds or a running process works in. It
reads each of those once, before letting any tree go, taking a record
or a process it can't read as nothing there. So a tree entered or
edited between those reads and the letting go is let go all the same,
its edits with it, whether the carried session came back or anything
else did. The node can't stop a settling it sees the session back
during, and keeps `settled` where `pi-carry` answered so. What it
came to is kept as a line of `settles.jsonl` beside `carries.jsonl`:
`carry`, the carry's id without its machine, `at`, and `did`, which
is `settled` with `let`, how many trees it let go, or `kept` with
`why`. Where `pi-carry` answered and settled nothing, by
its `failed` line, an end saying nothing it settled, or any other
exit, `why` says which, with `again`, `true`. Where its quest or
session begins with `-` and would be read as a flag, or it names
none, `pi-carry` isn't asked and the line has no `again`. A line
whose `did` is `arrived` is no answer of `pi-carry`: it says that
this node saw the carry's session on `to`, with `again`, `true`, and
neither `let` nor `why`. The node keeps it at the first look that
finds the carry `arrived` with no line of it, and only where the file
holds none of that carry once the node has its lock, so never over
an answer. Each carry's
newest line stands, even for a node started afresh: one without
`again` for good, so its trees stay, and a `kept` one with `again`
for a day,
when `pi-carry` is asked again while the carry is within the week,
since a shell or an editor standing in a tree may have left it since;
past the week nobody asks. An `arrived` line never stands: `pi-carry`
is asked once the carry was kept more than a day ago, as it is of a
carry with no line, and what it answers is the carry's newest line
after. A node from before this word reads past `arrived`, so it takes
the line as one of trees `pi-carry` kept: it asks `pi-carry` once
the carry was kept more than a day ago and the line more than a day
ago, saying in its log that it asks again and that `pi-carry` said
not why. Once a `kept` line is kept, the node tells
the carried session, at the address its carry names, wherever it runs
now: a finding from `mycelium@<machine>` saying its trees stay, why,
as `pi-carry` put it, and whether `pi-carry` is asked again, so the
session takes what's in them or lets them go. Once a `settled` line
follows a `kept` one, it is told they're let go since. It isn't told
where its line says what the one before it said, where the trees were
let go at first, nor where its session came back here, since the trees
are its own again. It is told at most once: a send that fails, or a
node stopped between keeping the line and sending, isn't tried again.
As the node keeps a line, it lets go of each kept more than a
fortnight before, since its carry was ordered before then and is no
longer looked at, and of any torn by a write cut short. One whose
`at` can't be read, or lies more than a fortnight ahead, stays, since
it wouldn't fade by itself, and each time a line is kept the node
names it on standard error, by its carry or else its line's number,
until it is removed by hand. The fortnight is twice the week, so a
clock stepped back by less than a week brings no carry back without
its line. A node keeps one line at a time under a lock on
`settles.jsonl.lock`, which holds too between two nodes given one
state folder, writes the file aside and moves it into place: a reader
sees the old lines or the new. Where it keeps a session seen back or
an arrival,
which it does on its loop, it asks for that lock for two seconds at
most, and once it gave up each such keeping after asks once, until
one has the lock or fails another way: a line not kept so is tried at
the next look, as
one whose file can't be written is, the log saying which carry and
why. An arrival not kept is tried only while this run of the node
holds that it saw it, so one never kept before the node stops is
lost as every arrival was before this word, and that carry is
settled only where its session is seen on `to` again. A settling
keeps what it came to
off the loop, and waits on the lock for as long as another holds it,
saying so in the log each minute. The file aside is made anew,
through no link left where it goes, and with the mode the file has.
One with
`again` whose session this node sees back here gets a line without
it, `why` saying so, at each look until that is kept, as does an
answer kept once it was seen back, since only a node that saw it come
back knows; a session back and ended again while the node was stopped
isn't seen. Trees let go don't come back if the node or `pi-carry` is
rolled back, though each one's branch still names its commits. What
asked nothing keeps no line: a `pi-carry` that didn't run, or one
that refuses the form as asked wrongly, with its exit 2, as one from
before settling gives, or 64, as core.nix's exit table spells that
refusal. That, and an answer lost, as when a signal ends the settling
or its line can't be kept, is asked again only once the node starts
afresh, which settling allows. Where the
file can't be read, nothing is settled. The carry's record then holds
`settle`, `{"did", "let" or "why", "again", "at"}`, its newest line,
and is shown for a day after it settled as well as a day after it was
kept, on every machine its `Carries` reach. Where that line is of an
arrival, `did` is `arrived` with neither `let` nor `why`, and `at` is
when the arrival was kept. Such a carry reads `arrived` from then on
while its session runs nowhere or on a third machine, where it read
`stuck` half an hour after it was kept, until it is seen back. A node
from before this word shows the record as it is told it.

A carry whose quest has ended is settled inside its day. The trees a
carried session left are let go by its done file, which lies in the
quest's scratch on the machine it left, and an end of a link that
finds a quest ended at both ends takes that scratch away (A Shared
Quest). So before it does, that end, which may be a process apart
from the node, reads `carries.jsonl` and, under its lock held two
seconds at most, `settles.jsonl` in the node's state folder. Where a
carry from this machine of that quest, the newest of its session and
kept within the week, has no line that stands for good, and its
session's done file lies in the quest's handover folder for this
machine, the scratch stays and is asked of again a minute on: through
a `kept` line with `again`, since `pi-carry` is asked again by the
same file, and until the week from the carry's order has passed.
Where no handover folder for this machine is in the scratch, neither
file is read and nothing is held. Where either can't be read, or the
lock isn't had, the scratch stays until they read, the log saying so
once a process. The end that holds a scratch so lays a mark,
`settles-ended/<quest>.jsonl` beside `settles.jsonl`: one line,
`at`, when it found the quest ended with a carry waited on, and
`waits`, at most eight of those carries, each `carry` and `address`.
It is written whole aside, for its own account alone, and moved into
place, with neither it nor its folder synced, since a mark lost is
laid again at the next try; and only where none stands that reads or
a carry waited on was kept after its `at`, never once a try. At each
look the node settles a carry from here that stands `arrived` and
was kept before the `at` of its quest's mark, whatever its day; one
kept after it, of a quest grown again, waits its day. A mark that
isn't there, is empty or says no time hurries nothing, and at most
its first 4096 bytes are read. The try that finds no carry waited on
takes the mark away, the log naming each carry it named that never
settled, whose trees stay for good; so does one that finds the
handover folder gone. At most 64 marks stand: past that none is
laid, the log saying so once, the scratch stays all the same and its
carry is settled at its day. A carry this node never saw arrive is
not hurried, so its scratch stays until the week has passed and its
trees stay after. A quest a session ends on the machine a carry left
has its scratch taken by that session's own program, which asks
nothing here. An end from before this word lays no mark and takes
the scratch as it did; a node from before it reads none and settles
at its day, the scratch held until that day.

A `pi-carry settle` of a whole carry says one line more, last, of
the record its machine keeps of the session it carried:
`{"kind": "record", "session", "whole"}`, with `lacks`, a list, where
something that session needs is only on this machine. As the program
ends, the node keeps what that line said as a line of
`carried-whole.jsonl` beside `settles.jsonl`: `carry`, `session` and
`at` as `settles.jsonl` says them, and `whole`, `true` or `false`,
with `lacks` beside `false`, a count of the things the line named;
a line that says whole and names something is kept as not whole. A
program that ran to its end and said no such line of the session, as
one from before this word does, is kept as a line with no `whole`,
which is not said whole. A settling of one tree keeps no such line,
nor does the taking of a scratch left that said none (A Node Asks
the Machine a Session Left to Take Its Scratch), and neither does
a program that refused the form, with its exit 2 or 64, one that
didn't run or one a signal ended, so the file is written only as a
carry settles or a taking says a record, and a node that settles
none makes none. Each carry's newest line stands, lines fade as those of
`settles.jsonl` do, and the file is kept under a lock on
`carried-whole.jsonl.lock` and moved into place whole. The node
keeps the program's own line and reads no file of that record, which
lies where a session's fenced command can write. A line that can't
be kept is said in the log, and its carry reads as unwhole until a
later settling of it is kept. What the node makes of these
lines it says in its machine's record (The Socket,
`carried_unwhole`).

The node writes down each carry it counts as left unwhole, a line
of `left-unwhole.jsonl` beside `carried-whole.jsonl`: `carry` and
`session` as `settles.jsonl` says them, `at`, when it was first
counted, and `back_at`, when its session was seen back on this
machine, where it was. A copy of the session that rests here in a
hold claimed for its carry (A Session at Rest Is Packed Where It
Lies) is the carry's own to end and no session seen back, so it
makes no mark. A line leaves by no age: it goes where a
settling of its carry says whole and where a newer carry of its
session is kept. A line marked `back_at` stays, its carry out of
the count, and loses the mark where its session is seen running
on another machine; a `back_at` that is no time written as `at`
is makes no mark. A build from before the mark makes the file
anew without it, and counts those carries. The node reads the
file once, as it first counts, and holds it from there on; it adds
a line at the file's end as a carry is first counted, and makes
the file aside and moves it into place as a line leaves or a mark
moves, and waits for neither to reach the disk, since a line a
stop loses is a carry counted again at the next count that finds
it. The file keeps 256 lines at the most, and where it holds as
many a line marked `back_at` gives way to a carry found left. A
line that reads as no carry is passed over, and where the file
can't be read or written the node goes by what this run of it read
and wrote: the log says each once.

On a machine where no person works, a carry's line also keeps
`held`, the id of the hold its session runs in here (A Held
Session). Such a session marks that hold parked as it leaves, with
`mycelium holds self park`, so its holder keeps it though the
program ended, and this machine holds the session until the other
does. At each look the node lets go, as `holds <id> end` does, each
hold named by a session's newest carry from here that stands parked
once the machine it went `to` holds that session, and says so in
its log. That machine holds it once two things are so: the session
wrote its done file here since the carry was ordered; and the one
presence this node keeps of the session stands on that machine,
whose node says a holder there keeps it, which its link writes into
the presence it carries as `heldAs`. A presence alone is its
session's word, so it lets no hold go, and one on any other machine,
or back on this one, is all the node sees of the session, so neither
does it. One refused or back keeps its hold, as does a hold another
session stands in here, running or parked. Where carries of two
sessions name one hold, the newest judges it alone, so a session
carried on from it later and held nowhere yet keeps it. So does one
whose program runs: the look passes it over, and the end reads the
hold again as it starts and keeps one whose record no longer says
parked, or
beside which a wake stands, saying so; while that wake stands each
look says both lines again. Only a wake not yet taken keeps a hold:
its holder takes one within a second, its record says parked until
the program it starts has had its turn, and a key or a steer wakes
one with no file. One woken so, or after that read, is ended all
the same, as its session is held elsewhere: a holder told to end
before its program started starts none, and a program just started
goes as its holder ends it or as its terminal goes. A hold being let go
is not ended a second time, and one that couldn't be ended is said
once and left to `mycelium holds <id> end`, until the node starts
again. A carry whose line names no hold lets none go: the person's
own carry keeps none, so a hold parked for one stands until it is
ended by hand. A made machine that sees its sibling's sessions only as
the stubs a home node relays reads no holder of theirs, so it keeps such
a hold too. A session that marks nothing ends its hold as it leaves,
as before.

A carry the person's own login asks, with `mycelium carry` or the
one-act `carry` ask, is kept in `carries.jsonl` too, as each `carry`
steer reaches a session here, and only where the asker was the
person's own, as this node judged it or, for a carry a link brought,
as the linked node said it checked: `by` is `person`, as the node
judged it and never as the steer said, since a steer that claims the
person and gives `by` is refused, and `fence` is the
fence its session runs in then, the stricter of what it claims and
the strictest it was seen in, which the start bringing it back
declares at least. It holds no `why`,
`asker`, `chain` or `source`, since the person gives no reason and is
asked by nobody. Its quest is the one whose record the node serves
holds the session running here, never the quest its presence claims,
but for a session a made machine's node carries on to a made machine
beside it (Carrying a Quest): held in no record, its carry is kept in
the quest it says it runs, so a failure has a line to stand beside.
Where the quest's sessions run on another machine, the one-act carry
is asked of that machine's node through the link, which keeps it so.
Before it asks, a node that shares quests gives the machine the carry
goes to a seat on the quest, where it knows that machine as one its
links serve as a worker, or as a machine it names for agents, which
reads as no worker from this node's start until its link is back:
the session carried
there writes the quest's record where it lands, and this node takes
nothing a worker says of a quest it never gave it. Whether that
worker takes carries is the asked node's to judge, so one this node
reads as taking none is seated all the same. A seat or a gift to
write that stands is left; a gift to read becomes the seat. The log
says the gift, and that it stays until the quest
ends or `mycelium unshare QEST-... --from MACHINE`. A seat given to a
machine that was given nothing of the quest is taken back where the
carry can have started no session there: no link took the ask, or
the asked node's refusal opens as its own of this carry, to this
machine, at the step `find`, `push` or `share`. A refusal at a later
step, or worded any other way, and an answer lost once the ask went
to a link leave the seat, since taking it back would leave there
what a session that did start writes of the record. A carry asked to
the machine the quest's sessions run on already leaves it whatever
the refusal, since they are there. Asks of one carry that are out at
once share its seat: one refused while another is out leaves the seat
to that one, and the last of them answered takes it back only where
none of them can have started a session, whichever gave it. An ask
dropped with no answer counts as one that may have. What the asks
found is kept in the node alone, so the ask that gives the carry's
seat first marks the carry as asked: a file
`asking/<machine>/<quest>` in the shares' state, holding the machine
it is asked of on one line, and on the next, where that ask marks
the machine as beginning the quest too, `began it for this carry`.
The mark goes once the last ask of that
carry out is answered, whatever the answer, after the seat is
settled; it stays where the last of them, or the one that gave the
seat, is dropped with no answer, whatever asks of that carry come
after. A node that starts on one
has no answer to that carry, stopped as it waited or having
dropped the ask, and settled nothing: a seat that still
reads as the carry's own is left, since a session may have started
there, and the log says so once, naming the machine asked and
`mycelium unshare QEST-... --from MACHINE`; of one a person gave
anew since, or that stands no more, nothing is said. Where the
mark says its ask marked the machine as beginning the quest too
and that mark stands, the log says once that it is left, and that
taking the seat back by hand leaves it. The carry's mark goes
either way; the folder it lay in stays. The seat given
so is marked as the carry's own: its mark in `given` holds the one
line `seat for a carry`, ended as a line is, and it is served as
any seat is. It is written aside, as `given.new` in the shares'
state, and renamed into place, so no look reads it empty, as a
gift to read. A person's word that gives the machine the quest
writes the mark as their gift from then, whether `--seat`,
`--write`, `--read`, `--attachments` or a share that only names the
machine, and the log says so where it stays a seat. The mark is
read again once the carry is refused, whatever the asks found, and
one that reads as the carry's own no more is left: the refusal says
that it was given anew since, or stands no more, and names no way
to take back what a person gave. Of the carry's own the refusal the
person is answered ends with which it was, and how a seat left is
taken back; the log says the same. The marks in `given` are written
and taken holding a lock on `given.lock` in the shares' state: each
word of a person's that gives a machine a quest or takes it back
holds it, as does the carry's seat as it is given, and as it is
taken back, its mark being read once more under the lock. So a gift
made as the carry is refused stands before that look and is left,
or waits until the seat is gone. A lock another holds is waited on
for five seconds and no longer, by the node and by a person's word
alike, since the node asks for it holding a quest's ledger and its
count of the carry's asks. Where the lock can't be had the
seat is left, and the refusal says how it is taken back by hand.
A link's end holds it too as it marks a quest's handover as taken
from a made machine beside for a carry (see A Link), and waits for it as
long, away from the thread its node serves on. A hold ends as its
holder lets go, by name: the lock is the open file's, so a process
the holder started meanwhile keeps a copy of it until it runs its
own program, which would else hold the lock that long.
Whoever holds a quest's ledger too takes that first; reading a mark
holds nothing, nor does a quest's end, nor a node's start as it
says what a carry left. A seat an earlier ask gave, and
one raised from a gift to read, marked as the person's as that gift
was, stand whatever comes. Nothing is shared
with this node's links again for it, so a sharing the person stopped
stays stopped. A seat that can't be marked refuses the carry before
anything is asked. A machine of the person's own is given nothing,
nor is one this node doesn't know. No seat is given on a quest this
machine doesn't share, one that ended among them, since none of it
is served and no end would take the seat back; nor on one a person
stopped sharing here, whatever ledger of it is left, or one shared
here only for the quests under it, since a worker's link is served
neither. Nor is one given while a file of the quest's handover on
this machine names a secret, or while that can't be told: a machine
seated on a quest may ask that handover by name, and a carry made
from here gives no worker such a one. That look is made once, as
the seat is given, and of the handover alone, though a machine
seated on a quest may ask by name any file of a scratch folder the
quest's ledger shares. What is written to the handover after, and
each other folder, is judged by name instead, where the machine
doesn't hold the quest by a person's word, as one whose seat is
the carry's own doesn't, nor one whose mark can't be read: a file
whose name, or a folder's above it, says it holds a secret is
refused as it is asked and stays home at each look and each send,
whenever it was written and whatever gift stood when it was first
named. The log says so as it says any ask by name refused, with
the word that gives the seat by hand. A seat a person gave is sent
what they shared. The quest's ledger is held
from that judging until the seat is marked, so no end or stop of
the quest comes between the two, and the seat is looked for once
more under it, so two asks of one carry begun together give one
seat, the carry's. Where the seat is withheld the
carry is asked all the same, and the log says why and that
what is written where the session lands stays there. A quest a
worker began is here by a worker's word alone, so a machine given
nothing of it is seated on it as one that began it too: this node
marks it in `begun` for that machine, as one taken up, before it
gives the seat, and refuses the carry where it can't. What that
machine writes of the record then comes home, and no gate's file
and no outbox file is taken from it of the quest, nor any gate it
asks of it answered, as of one it began itself. Whether a worker
began the quest is read from this machine's `begun` alone, which
marks those a worker began through a link to this machine: one a
worker began through another of the person's machines reads here
as a quest no worker began, and is seated as such. Where the marks
there can't be looked at, the machine is given no seat and no mark,
since nothing then says by whose word the quest is here; the log
says so, and the carry is asked all the same. The
mark made stands while the seat does, and after: a later gift of
the quest to that machine answers it no gate either, and it counts
among the 1,024 of that machine's that stand here. Only the carry
whose ask made it takes it away, as its mark as asked says: with
the seat it takes back where it landed nowhere, or where that seat
couldn't be marked. One that stood before the ask is left, as is
one whose seat is left or was given anew by a person; so is one of
a node stopped between making it and the seat. A machine
the person gave the quest to read is seated with no mark. The log
says which.
Once that node answers that it carried, the node that asked keeps a
line too, in `carries-asked.jsonl` beside `carries.jsonl`, of each
session the answer names by address that it saw living there in that
quest itself as it asked: `at` when the answer came, `by` `person`,
`session` the id it holds that session under, never one the answer
gives, its `address`, `quest`, `from` that machine, and `to` the
machine the ask named, whatever the answer names. An address two
sessions went by there keeps no line, nor does a session held under
no id or whose presence doesn't name the one it is held under, nor
any past the first sixteen an answer names, nor one it names by no
address or names again; the log counts those the answer named that
kept none. Once its lines are added, each in one write, the file lets
go of those kept over a day ago, of any that is no line with a time,
and of all but its two hundred newest, since none older is told, nor
more at once. A node keeps one carry's lines at a time under a lock
on `carries-asked.jsonl.lock`, which holds too between two nodes
given one state folder; where any line is to go it writes the file
aside, syncs it and moves it into place, so a reader sees the old
lines or the new and a stop part way leaves those it held, the file
aside made as the settles' is. Where the
file can't be written again the lines added stand; where the lock
can't be had, or another held it each time it was asked for through
a minute, which the carry's answer waits out, they are added without
it and none is let go. The log
says either. A keeping that holds the lock still, stopped part way
through writing the file again, writes over lines added so as it goes
on, which no log says. A carry that failed or was refused
keeps no line, nor does one whose answer never came, as where the
link dropped while it waited, though its session may have gone all
the same. These lines are told with the node's own carries, each by
its time, as `left`, and nothing settles by them; where the file
can't be read none of them is told, the log saying so once.
A carry naming no machine but this one, or of a session no quest's
record holds running here, is carried with no line, since nothing
settles a carry without its quest, and the node's log says why, as
it does for a carry whose asker's process it can't tell as the
person's own login. One that can't be kept isn't carried, so its line
is kept before the steer is delivered: one delivered with no line
would leave its trees to nobody. A steer that then fails leaves its
line, which stands `ordered` while its session runs here, so isn't
settled. A kept one is served, told to linked machines and settled as
any carry a node keeps is. A one-act carry
asked of a node its quest doesn't run on is kept where it runs: that
node takes the asker as the person's on the word of the node that
asked it over the link, as it takes any steer a link carries, then
steers its own sessions through its own socket, where it is the
person's own login. A steer a link carries to an inbox keeps no line,
since that end knows no sessions or quests.

### A Session at Rest Is Packed Where It Lies

A parked session told to carry is woken to pack itself: a pi is
started, and a turn bought, to end again. Where every word below is
in hand, a node asked a session's carry by a program (The Socket,
`"CarryAsked"`) tells that session nothing and packs it itself, by a
run of the harness's own pack word, and the machine it goes to lands
it parked. Where any word is missing the session is told and woken as
above; a missing word refuses nothing. A carry a node makes to ease
its machine, and one a session asks of itself, are told and woken.

The words, each said by who knows it:

- The machine it goes to lands a session parked. Three say so: the
  link's own end, as it takes that machine's asks (`lands_parked` in
  its hello, A Link); what the machine declares of its launcher
  (`lands_parked`, The Socket); and the line its harness prints of
  what its arrival takes, `"landsParked": true` in `carry_takes`.
- This machine's harness packs a session at rest: `"packsParked":
  true` in its own `carry_takes`.
- The hold's holder honours a claim, and no claim stands on the hold
  (A Held Session).
- The session rests: it stands parked here under the hold its
  presence names, with no wake written, no steer unread in an inbox
  of its addresses, no line a look owes it or is to judge, its own
  time not come, and no sense held for it. A look that runs as the
  node asks is read as a line owed.
- The node starts sessions apart from itself, as an agents' machine
  does.

The node judges them under the lock carries are made under, after
every check a carry told passes. For a session that goes so it lays
the claim on the hold, naming the carry as `<session>:<at>` of its
line and the word the run is laid under, `packs-<hold>-<began>`, the
carry's start in milliseconds; and the carry's line says `"packs":
{"run": <word>, "life_s": <seconds>}`. An asker's own `packs` is
never kept. A claim that can't be laid leaves the session told and
woken. No steer is written and no wake.

Before the carry waits on the session's done file, the node waits up
to ten seconds for the hold's record to answer the claim by that
word, and lays the run (The Socket, A Laid Run) under it: `env
PI_SANDBOX=<fence> PI_QUEST_WORKSPACES=<scratch>
TMPDIR=<scratch>/QEST-.../tmp pi-carry QEST-... --to <machine>
--session <id> --parked`, with `MYCELIUM_WORKER_SOCKET` where the
node serves one, and `--hypha` last only where the carry is whole
and tells one session. `TMPDIR` names a folder of the hypha's own
scratch because a fence that is told the scratches' root keeps it
read-only and leaves writable only the scratch that word names, and
the pack writes the handover there. The fence
is the node's own word of the hold, never the session's, and where
that word is none the run says `-u PI_SANDBOX` in its place, since
the run is itself fenced; the run is
vouched as an agent in that fence, the agent fence at the least,
charged to the session, pinned to this machine, and lives sixty
seconds at most. Asked twice under one word, the first run answers.
A record that answers another run or none in time, one that can
answer none, and a run that can't be laid each leave the claim
lifted and the session told its carry and woken.

Until the run has put the session's done file in place, dated since
the carry began, the wake wins. The node looks each fifty
milliseconds: where the run ended with no done file, or something
would wake the hold were it not claimed (a wake written, a steer
unread, a line owed, its own time come), the run is ended and seen
ended, the done file is looked for once more, and without one the
claim is lifted and the session is told its carry and woken. Nothing
was sent or removed by that point. From the done file on the claim
holds until the carry ends, and the carry goes on from the file as
it does for a session that packed itself.

Where such a carry fails with nothing started where it went, the
node says the failed word beside the done file as for any carry,
lifts the claim, starts no pi and asks the session nothing: its hold
is its holder's again, and what wakes it starts it. Where that word
can't be said, or the session's harness opens no log on it, the
claim stands, and the finding says so, since a pi started there
would read a log its done file says went away.

Where the carry goes through, the node ends the claim and the copy
under it once the carry's own wait is answered (A Held Session). It
hands that end no time of the park: the one time written of it lies
in the done file, in a folder any fenced command of the session
writes, and a node that passed it on would say as its own word what
such a command could have laid there. So the program that settles
the carry reads the done file itself, at the session's own level,
and a command of the session that spoils that file can have its own
session's standing park retired or a left one kept. The
carry reads the node's word twice on the way: which machine lands a
session parked, read once as the carry begins, and, where the run
was laid with `--hypha`, whether that run ended with code 0 by the
node's own record of it, asked once the run is seen ended, which
alone has the carry run no second program for what no session
holds.

Where it fails at a step by which a start may have been asked,
nothing is brought back, as for any carry, and the claim stands.
The node asks after it as it asks after every such carry (above),
and after this one whatever stands here and whatever another
machine says: under the claim its session stands here only as the
copy the carry left. That none began there brings the session back
by the failed word as in the paragraph before, the claim lifted and
no pi started; where another machine says the session lives, that
yes brings nothing back. A no that ends `parked, is its arrival's
or names it` and names the hold the carry's start was answered with
says the session rests where it went, so the claim and the copy
under it are ended as where the carry goes through. The hold is
read from the no's own words, `the hold <id> here, ` before that
ending; words that read otherwise name none. Any other answer
leaves the claim, and the carry is asked after again.

A node that stops leaves its claims, and what it knew of each was
in its memory. At each look, before it keeps the carries a stopped
run left, a node takes each claim here whose claimer has ended.
A mark that can't be read, or that names no carry the node keeps
from this machine, is lifted, and the log says so. One whose carry
has a failure or a settling kept is left to that. Of the rest, a
run laid under the claim's word that runs is asked to end, and the
claim is looked at again at the look after; where none runs and
the session left no done file since the carry was ordered, the
claim is lifted and the carry kept as failed at `tell`, why saying
the node was stopped before it packed the session, and told as any
carry a stopped run left; where the done file stands, the claim
stays for the failure the look keeps of that carry, which lifts it
as above. A holder reads a claim whose claimer has ended as none
(A Held Session), so a word that reaches the hold between the stop
and that look starts its pi, which reads the done file as its own
carry's until the failed word stands.

Known wrong: the line's `packs` says the road the node took as it
kept the carry, not that the run packed the session; the log says
which. A session at rest with a turn it meant to go on with lands
parked and goes on at the next word for it. A copy whose carry
failed after a start may have been asked stays claimed for as long
as the machine it went to answers neither that none began nor that
it rests in that start's hold, past the day a carry is asked after
too.

### Only a Session Shown to Be Work Is Carried

A session leaves a person's own machines only where it is shown to
be the realm's work. Such a machine keeps sessions that are none:
a session presents to its machine's first realm unless it is told
another, so a person's own, on no quest or on one of another realm,
stand in the same node's list as the realm's work does, and that a
node lists a session says nothing of whose it is. So each carry a
node keeps and tells there, one a session
asks of itself, one the node makes to ease itself and one a program
asks by the unit its machine declares, and the person's own typed
carry, which the node only tells, is put to the one judge that
answers a read across a link (`EntriesAs`, The Daemon Interface): the
node's record lists the session on a quest, that quest's README names
this node's own realm, read to the letter as a read's is, and the
quest is one whose documents this node sends by name. Any other, a
session on no quest, one on a quest that names no realm or another's
or keeps its documents home, one whose quest's README can't be read
and any session of a node that keeps no store to show it by, is
refused as `MACHINE doesn't carry ADDRESS: its node finds it on no
hypha its realm shares, so nothing shows its words may leave: start a
new session on TO instead`, `elsewhere` for `on TO` where the carry
names no machine, one line for every reason, 238 characters where the
address is 36 and each machine's name 34. The reason is kept on the
machine and never sent, a line of the day's file in the folder
`leaves` whose `road` is `carry`, beside one that says `may-leave`
for each session that went.

One session is shown to be the realm's work without its quest
saying so: one whose own presence, written on this machine, says
`"realmChosenBy": "launcher"`, the word of a starter by which the
person chose the session's realm as it began. It goes on no quest,
and on a quest whose README can be opened and says no realm but
this node's, read as a read reads one (`EntriesAs`), by a carry, a
typed line and a run alike (The Socket), and the day's file says
`may-leave` of it as of any other. A quest whose README says
another realm, one whose README can't be opened, one kept home
and, of a session on a quest, a node that keeps no store hold it
back as they hold any other. The words that count are a closed
list, and `launcher` is the whole of it: a cell's start, a
session's own and a node's each take the realm of whatever asked
them, which may itself have come to the realm by default, so the
word of any other starter, one this node doesn't know and one that
is no string are read as none. A node from before this reads
nothing under the key.

The person's own typed carry is judged with the rest, so a slip takes
nothing of theirs off their machines, but its refusal is no dead end:
many a quest that is work never said its realm. One word carries
such a session all the same, and it is the person's alone. `mycelium
carry QUEST --to MACHINE --though-unshown` says it, never with
`--why`, as the key `"though_unshown": true` beside each carry the
command asks its node to tell: `{"act": "carry", "to", "from":
"person", "though_unshown": true}`. The key is no word of a steer, so
it is written to no session's inbox and crosses no link. The node
takes it only where the judge refused and the node itself judged the
process that asks the person's own login. In an orchestrator's
order, a session's own asking, a program's, an agent's steer and a
steer a link's end vouches for, it is passed over and the refusal
stands. One carry is one use: nothing is kept that lets the next
carry by. Each session so carried is a line of the day's file whose
`answer` is `persons-word`, every use of it, and the log says each.
To their own login the refusal ends on that door, `MACHINE doesn't
carry ADDRESS: its node finds it on no hypha its realm shares, so
nothing shows its words may leave: ask again with --though-unshown to
carry it all the same`, 233 characters at those lengths.

It is the last thing a carry is judged by, after every refusal that
names something its asker can mend, and before anything is kept or
told, so a line of that record is a carry that would have been made;
of a quest carried whole, one session refused keeps them all.

It is asked only of a carry from a machine nothing made to one
something made, the one carry that takes a session off a person's
own machines. The machine a session runs on is one made only where
its store names the machine that made it and it declares itself a
worker; a record of a maker alone doesn't make it one, since an end
that says first that it made a person's machine writes that record,
and where either can't be read the carry is judged. A machine made
to work runs what the realm's own nodes started there and what was
judged as it left another, and its store holds a quest's README only
once its share has crossed, so a judge there would refuse the carries
that empty it, for a file that is seconds late. One carry between
two made machines is asked it all the same, of its quest and not its
session: a session's own that goes on the leaving machine's own word
([A Session Carrying Itself](#a-session-carrying-itself)), which no
other word holds to the realm. And a carry to
another of the person's own machines passes, whoever asks it, since
nothing leaves them by it. The machine it goes to is one of theirs
only by what the node itself holds of it, never by a record alone: a
link spoke of it since the node began, so the node holds how it was
reached, and that was not as a worker; the node holds it for no
agents to share; and it declares nothing a worker is held by, a cost,
an end or a network this node guards. One the node keeps nothing of,
one no link spoke of this run and one that declares nothing is
judged.

### A Session Carrying Itself

A session carries itself with a steer `{"act": "self-carry", "to":
<machine>, "why": <reason>}` to its own address. The node proves who
asks as A Node Tells a Session to Carry Itself says, by the client's
process, never by what the session says, and takes it only where the
session asking is the session carried; any other is refused, naming
who asked. It needs no orchestrator and no quest's record to prove it,
and never speaks as the person. Its ground is judged as said
there, never looser than it stands on, and it is told to the session
as `ordered-carry` with `by` and `from` its own address, so it arrives
carried by itself for its reason, answered `Steered` with that `by`.
It is kept in `carries.jsonl` with `by` its address, `asker` its
session, `itself` true, and the quest the quests' record holds it in,
or else the one its presence names, since only its own trees settle.
`mycelium carry QUEST --to <machine> --itself --why <reason>`, run
from the session's own pi, asks it for the session `PI_SESSION_ID`
names: the quest's other sessions here stay and are named in the
Find line and in `skipped`, and what none of them held stays with
them, so the quest's own trees aren't carried. The command ends once
the session is told, answering `handed`. The node carries on from
there, in the background, saying each step in its own log. It waits for
the session to carry and end, then shares and starts it on the other
machine, carried by itself. Only that session's done file starts there,
and the quest's where no other session of it runs here. Those steps are
asked of the node as the session was judged when it asked the carry,
while it still ran: who asked, the session its start counts toward, and
whether it was shown unfenced. Its start is judged as a client's would
be on every other count. A node sharing no quest refuses the carry.
So does a node that couldn't share the session's quest: one that
keeps no folder of it, as `NAME keeps no folder of QUEST, so a carry
would end ADDRESS and share nothing; none is made. Share the hypha
with NAME from a machine that keeps it, then ask again`, and one
whose record of it waits for another machine's copy, as `ADDRESS
isn't carried to MACHINE:` and then the words a share of it from
there is refused in (A Shared Quest). The share step refuses both,
and by then the session was told, carried its work into the handover
and ended, so each is refused as the carry is judged, after every
refusal of the machine it goes to and before the last thing a carry
is judged by, whether its session is shown to be the realm's work
(above), with nothing kept and nobody told. A node that shares no
quests reads no folder and refuses no carry by this: the command
that carries the rest shares from places of its own. Every carry a
node makes is judged so, on its own socket and its worker socket
alike: a program's ask of a made machine's
session and the node's own look to ease its machine, as well as a
session's own. A carry the person types is none the node makes:
the command's own steps make it, and the node only tells its
session. The command asks whether the quest's record waits and
never whether the quest has a folder on that machine. So the node
asks both, of the quest the carry's line is kept in, once it is
asked to tell the session and before the carry is judged to leave
or anything is kept, and refuses in the same words.
So does a node whose person stopped agents' starts, of a session
that asks as an agent, a made machine's session among them, while that
stop stands or whether it stands can't be told: the stop would refuse
the start that carries it on, so the session is told nothing and runs on
where it is. The stop is read each time the carry is judged, so one
made while a made machine beside is asked is seen before the session is
told.
A node refuses an agent's carry of a session that ran on it again
after three failed carries of an agent's that began within the hour,
on each of two roads: the session's own carry, where it asks as an
agent; and the carry a program on a
made machine's maker asks of its session. So inside that hour neither
moves such a session, on a node that has run since those
carries began; the node's own look is held by a count of its own, below.
Each is refused before the session is told and with no carry kept,
in words of its own, where `NAME` is the machine the session was
run again on. The count is read at each judging, and an ask
is judged again once the made machine beside was asked what the first
judging owed it. So where an agent asks, a made machine is asked only
for a session the first judging found below its count, and the second
refuses it for its count only where the return that brought it there
was noted between the two, or the machine's clock was set back
across the minute a wait ends. The
session's own carry: `ADDRESS was closed and run again on NAME by 3
failed carries begun within the hour, so an agent's carry of it
waits until HH:MMZ: ask it again then. Nothing you ask lifts that
wait: where it must move sooner, tell your orchestrator, as a
finding`. A program's: `ADDRESS
was closed and run again on NAME by 3 failed carries begun within the
hour, so a program's carry of its seat waits until HH:MMZ: ask it
again then. Nothing a program asks lifts that wait: where the seat
must move sooner, a session that meets this tells its orchestrator,
as a finding`. The
look a command asks before it tells any session (`"Takes"`) is asked
it too, where an agent asks it of a carry said `ordered`: of every
session whose arrival it names. It is refused, for the session whose
wait ends last, as `ADDRESS was closed and run again on NAME by 3
failed carries begun within the hour, so an agent's order to carry
it waits until HH:MMZ: order it again then. Nothing an agent asks
lifts that wait: where it must move sooner, a session that meets
this tells its orchestrator, as a finding`; or in the words of a
session's own carry, where the asker's start counts toward that
session. The command says it as any refused look, `QUEST isn't
carried to tern now: ADDRESS was closed and run again on NAME by 3
failed carries begun within the hour, ...`. So the command that
carries a quest, which asks the look before it tells any session,
tells none of
the quest's sessions where one of them is at its count. A look said
`told` is asked no count. The node checks that word
against nothing: a look starts, counts and books nothing. A node
built before
the word passes over it, and asks an agent's look again the count as
it asks the first. The look
proves no orchestration: any agent that
asks one said `ordered` is told, of a session it names that is at
its count, the address it goes by here and the minute its wait ends.
A carry that
fails with nothing started closes
its session, and the session comes back by a start no limit on new
work counts or by its own holder, so until this was asked nothing
bounded how often an agent could have that done to one session. A
carry is counted by when it began, where the node carried it on as
an agent's. The node notes a return for each session that left for
the carry, ahead of the word it leaves in the handover, one that
still ran here or that it couldn't judge as it first waited among
them, since the word is said of each: once that word stands the
session's own holder may have it run again, and a carry asked of it
from then finds the return counted. The note is taken back, and that
carry counted for nothing, in three places: as the carry failed the
node said no word of the session; the node, its wait for the session
over, takes its word back or finds it gone, and the session's done
file still stands; or the node asks the session's start itself and
is refused, though the word of that start stands. A start so refused
that the node makes later, once the person's stop is let go or the
limits have room, is noted as it is made. Else the note stays.
Whether it
said a word the node knows by what it answered as it said it, and
reads no file after for: it says the words one after another,
waiting before each for the hold on its done file, so a session may
run again on the first while the node is still at the last. A
harness sets a session's done file aside as its log opens, so a done
file gone once the node's wait is over is read as a session its own
holder ran on the word, unseen, and the note stays, whether the node
then leaves the word or takes it back. A done file that stands is
read as a word nothing ran the session on, which rests on the harness
and on nothing the node reads: a harness that sets the done file
aside later than the node looks, or never, ran the session on the
word and has that return's note taken back. Where the node
takes the word back it looks at the done file once the word is away,
or found gone as it went to take it. Where it meant to start the
session it looks before it finds the word gone, so a harness that
opens the session's log between that look and that finding is missed
too.
The note stays too where the
word couldn't be taken back, and where the word is left standing and
the node starts nothing: the session still ran here as the node's
first wait of a minute ended, a hold still named it a minute on, the
sessions weren't judged anew in time, or the harness the session
last ran under opens no log on the word of a start that never left.
Such a session's own holder may yet
run it on that word, and run or not, that carry counts toward the
three for an hour from when it began: an agent has one carry fewer
of that session in that hour for a return that may never come, and a
session its person starts by hand in that hour is counted as one the
word brought back. Some roads back are noted by nothing, these two
among them. The word of a start the node was refused stands, until
the node makes that start or for good where it was refused for a
cause the node asks no more, and a session its person starts by hand
on it is uncounted. And the node says its word of
every session in the handover whose newest carry it keeps as failed
with no start asked and whose done file nothing has started from,
so a session of another failed carry of the quest may be given its
word as this one fails, and run again on it uncounted. And the note
and each take-back are judged from what the handover holds and what
the sessions' presence says, which the sessions counted may write
too: the count holds for an agent that leaves both as its harness
wrote them, and a done file laid in the handover for a session that
never left reads as one slow to close, whose carry is counted.
Until the note was laid ahead of the word, an agent's carry asked
after a session's own holder took it back from a third failed carry,
and before the node saw it run, was let past the count and closed it
again, as often as that was done. The person's carry is counted
for nothing, and the node's own carry to ease its machine is counted,
since it asks as an agent. The node's look to ease its machine is
asked nothing here and is held by its own count, which passes over a
session it chose within the day ([A Machine Easing
Itself](#a-machine-easing-itself)). The wait ends an hour after the
earliest of the last three such carries began, said as the whole
minute at or after that in UTC, with its `Z` and no day, so one that
ends past midnight reads as an earlier time than now. A noted carry
dated ahead of the node's clock, as a clock set back leaves one, is
counted until an hour past its date, for as long as it is one of
the last three the node keeps noted of the session, by when each
began: no carry begun before it puts it behind those three, however
many are noted after, so for that long two more the node keeps
noted, begun within the hour, hold an agent's carry. It keeps four
at most of a session, letting the one begun first go as a fifth is
noted, and a note taken back after brings none it let go into the
count again: where five were noted and two of the four kept are
then taken back, it has two left to count, though three of the five
were never taken back. A clock set back makes every note the node
keeps younger at once, by as far as it went back, so a session's
last three then hold an agent's carry wherever the earliest of them
is within the hour by the clock as it then reads, ones that had
gone out of the hour among them, until an hour past that earliest.
Where that is more than a day on, the minute said, naming no day,
comes round before the wait ends, and an agent asking at it is held
and told the same minute again. A note taken back aside, such a
wait ends as the clock comes to it or as the node is started again.
Where the hour past the earliest of the three, or the whole minute
at or after it, is past the last time the node can hold, late in
the year 9999, the count holds nothing and the carry goes ahead.
The count is
the session's own, by its id, kept in the node's memory alone, so a
node started again has counted nothing, and one stopped between a
note and its word left no note: where its record keeps the failure
as told to nobody, the node started again does of the carry what its
failing did, and notes the return as it does. The person's carry of
such a session is asked nothing.
A made machine's session has no node socket to steer through, so it
asks the same of its node's worker socket (`"CarryOwn"`, [The
Worker Socket](the-socket/the-worker-socket.md#the-worker-socket)).

A made machine's session carries itself to a made machine beside it
over the link the two hold, whatever the machine that made them said
and whether or not it can be reached. Where that machine said the one
beside was given the session's quest, the carry goes on that word.
Where it said nothing of the two, the carry goes on the leaving
machine's own word, and four things hold it. The machine named is one
the leaving node hears as a worker machine beside it, never itself or
the machine that made it: `MACHINE hears no worker machine "TO" beside
it, so ADDRESS isn't carried there: ask the same carry to one beside
MACHINE`, TO said back as it was asked, 235 characters where the
address is 36 and each machine's name 34. The quest the carry is made
in is shown to be the realm's work: the one judge of what leaves a
person's machines ([Only a Session Shown to Be Work Is
Carried](#only-a-session-shown-to-be-work-is-carried)) is asked of
that quest on the made machine, for this carry alone, so a quest whose
README there names no realm or another's, keeps its documents home or
can't be read stays, refused in that judge's one line and kept in its
record, before the machine beside is asked anything. The leaving
machine has sent the machine named fewer hyphae on its own word than
a machine takes on one machine's, or the session's hypha among them.
Its node counts them from its own record of carries alone: each
carry it keeps from itself to that machine, a hypha once however
many of its sessions went, except those of a hypha that the machine
that made the two said that machine was given, which ride that word.
Where it counts 32 and the session's hypha is none of them it
refuses, with the session told nothing, no line kept and the machine
beside asked nothing: `MACHINE has sent TO 32 hyphae on its own word,
its most to one machine, and ADDRESS's is none of them, so it isn't
carried: ask for another machine`, 235 characters where the address
is 36 and each machine's name 34. A carry its session refused, or
that failed, is counted as any kept, and while the record keeps the
carry the count falls only as the machine that made the two says
that machine was given a hypha counted: the machine beside holds a
hypha after the session it came for has settled there, and says
nothing of when it lets one go, so a machine that sent one machine
32 sends its next hypha to another. The count is the leaving
machine's because the machine beside counts an arrival only as it
comes: asked first of
carries made at once it says yes to each, and one past its count
would be refused there with its session ended. A record of carries
that can't be read is no count, and the carry is refused for that as
any is. And the machine
beside, asked first as below, takes it: on the leaving machine's word
it lets a session only of a quest it holds nothing of, 32 such quests
of one machine and 64 of all, and none a person took back from that
machine there (A Link). A place among those frees with no person's
command: as the machine that made the two says the leaving machine
was given the quest, and once none of the quest is held there and six
hours have passed since it came. Its no reads as any other of its
refusals, so
the leaving machine learns nothing of what it holds. The node's log
says of a carry so asked `, on MACHINE's own word`. The quest's
record crosses with a session so carried, over the same link and
from the leaving machine alone: each file of it a made machine may
write, and its README as a first copy (A Shared Quest). What a
session so carried writes of its quest on the machine it landed on
is taken by the machine that made the two once that machine hears of
the carry, from the leaving machine or by the line it swore to the
machine it landed on, and gives the landing machine the quest
(above), and not before, since it takes nothing of a quest it never
gave. KNOWN WRONG: where the machine that made the two hears of the
carry neither way, as where the leaving machine kept no key to swear
by, what the session writes stays on the machine it landed on; the
session can't carry itself back to the
machine it left, which holds the quest, nor on to a third before the
quest's README has crossed to the machine it landed on, at the two
machines' next look of their link; a session of a quest the
machine beside holds any of waits on its maker's word as before; a
hypha a sprout of the leaving machine gave the machine beside on its
own word (`carries-given.jsonl`, above) is none the leaving machine
counts, though the machine beside holds it on that word, so such
gifts fill its 32 uncounted until the machine that made the two says
it was given them; and
no leaving machine counts the 64 of all machines: the machine beside
says no to one past it as it is asked first, but an arrival it
weighed counts nothing until it comes, so of carries from several
machines weighed at once, one past the 64 is refused as it arrives,
its session ended.

A session whose quest ended on the made machine it rests on is
carried off it the same way, on that machine's own word, since
the machine that made it gives a quest that ended to no machine.
Its own asking goes so, and so does that of a program on the
machine that made it, whose asking keeps no word of a gift for
such a quest (The Socket, `"CarryAsked"`). The handover the
session writes after the end crosses with it, the one folder of
an ended quest's scratch that does, and for six hours from the
carry's marks neither of the two machines stops its share of the
quest or takes that scratch away (A Shared Quest). KNOWN WRONG:
a machine beside it that holds any of the quest, as one given it
before it ended, takes it on no machine's own word, so such a
session is carried only to a machine that holds none of it; and
its handover crosses only to a made machine beside it, and by no
road to the machine that made them.

Before a made machine's node keeps or tells a carry of a session to a
made machine beside it (the session's own, one a program on its maker
asks, or one it makes to ease itself), it asks that made machine, with
the session still running. First what the made machine declares: one
that doesn't say `arrives_fenced` is carried no session, `ADDRESS isn't
carried to ROOM: ROOM, a room beside this one, doesn't say that its
launcher makes an arrival a session (`arrives_fenced` in what it
declares), so a seat carried there would end here and start nowhere`.
The person's own carry between two made machines is refused in the same
words, whether the leaving made machine's node carries it on or leaves
it to the steps that asked it, and is asked nothing more: the machine
that made both tells the made machine it goes to of that carry over
another link, and an ask could come before that word. Then the made
machine's end of the link between them, once (`Weigh`, A Link): on
anything but `"Weighed"` within ten seconds the carry is refused,
`ADDRESS isn't carried to ROOM, and still runs on NAME: ROOM was asked
first whether it would let its arrival, and didn't say it would: WHY`,
NAME being the machine the session runs on and WHY the made machine's
own words, that no link reaches it, or that its link is too old to
carry the ask. It is asked once a carry and never
again of itself. The ask is made with no carry's lock held, so no other
carry on the machine waits behind a made machine that answers nothing,
and the ten seconds are over the whole of it, the dial of a link let
rest among them. With the yes the carry is judged again from its
beginning, as any carry asked then would be, and the yes lets that
one carry alone: where the carry judged again is of another
session, made machine, quest, asker or reason it is refused, `ADDRESS
isn't carried to ROOM, and still runs
on NAME: ROOM was asked first whether
it would let its arrival, and by its answer the carry that would be
made was another than the one it was asked of, so its yes isn't
taken for this one; a carry asked anew asks it anew`. A yes
foresees no launcher that starts and dies, no start the made machine's
node then refuses to place and no mark that can't be made: those
leave the session ended with its arrival failed, which the
node of the made machine it left mends by asking after the arrival
(`Unbegun`). A carry from the machine that made one, or from any
machine that is no made machine, is asked neither. A made machine that
can't read which machine made it, or which made machines that machine
named beside it, can't tell a made machine beside from any other
machine, so it carries no session to a machine it can't tell of:
`ADDRESS isn't carried to ROOM: whether ROOM is a room beside this one
couldn't be read, so ROOM couldn't be asked first whether it would let
its arrival: WHAT`, WHAT being what couldn't be read, and `, and still
runs here` after ROOM as above where the node had the carry to keep.
Where the made machines' record is what can't be read, the machine that
made it is still told from them, and a carry to it goes as before. Where
the record of its maker can't be read, or is there and names no machine,
no carry goes to any machine, the one that made it among them. Its
look keeps a session from such a machine in the same words. It reads
again at the next carry asked. The node's log says such a refusal
too, in the same words and `; said once in ten minutes for a seat
and a cause, N more unsaid since the last` after them: once in ten
minutes for a session, whichever carry of it was refused, so a reader
of the log counts a made machine that can't read its records and no
asker fills the log. A session's own carry and a program's are refused
before that where what the machine that made it said the made machine
beside was given can't be read, in words that send their reader to
the log; the log says why at the same pace, counted apart, with the
same words after it.

### A Session Asks the Machine It Left to Settle

A session carried from a machine leaves its trees there for a day,
and for good where that machine's node kept no word that it arrived
before the session was carried on. The session knows its carry is
done, and only the node of the machine it left reads the carries
that machine kept and runs what lets their trees go. So the session
asks its own machine's node, which asks that node over their link.

The session asks `{"Settle": {"machine", "tree"}}` at its node's
socket, or on a worker machine at the worker socket, as the first
ask of a connection of its own. `machine` is the machine it was
carried from, and `tree` the one tree to let go, as its whole path
there, left out for every tree the carry left. It names no session,
and one it names is passed over: the node asks for the session it
reads asking, at its own socket the one it proves the asking
process to own and at the worker socket the one session of the
hold that process runs in (The Worker Socket), so one session has
let go no other's trees. An asker it proves no session asks no
machine. It asks none either by a name that is empty, past 253
bytes or holds a space or a control character, or of a tree by no
whole path or past 4096 bytes, `HERE asks no machine to settle a
carry by a name that is none or past 253 bytes, or of a tree by no
whole path or one past 4096; name the machine you were carried from
and a tree as its path there`; nor of itself, `HERE is the machine
that session runs on, and its trees there are in use; name the
machine it was carried from`.

The node hands the ask to the link that reaches `machine` now, which
carries it as `Settle` (A Link, frame 47) to an end that hands its
own node `{"SettleAsked": {"session", "tree", "from"}}`, `from` the
machine its link proved. The ask is made once and waited on two
minutes; it is put to no second link where the first dropped it,
and nothing asks it again, since a settling begun runs to its end
there whether or not its answer comes. So what the session is told
says whether that machine was asked: `HERE asked nothing, so no
tree was let go: WHY; ask again once a link reaches that machine`
where no link reached it, and `HERE heard no answer to its ask:
WHY; the settling may run there yet, so look at what trees stand
there before asking again` where the ask went and its link dropped
or two minutes passed, WHY the link's own word of which. An end, or
a link here, from before this word is asked nothing, and the session
is told so and to ask again once that node or that link is started
afresh.

The node asked honours the ask by four things it reads itself, and
by no word of the asker's but the session and the tree. The asker
is the end of its link with `from`, proved as an asker that relays
a start is, else `HERE lets a carried session's trees go only as
the end of its link with the machine that asks, and this asker
isn't proved that end: ask it of the node where that session
runs`; a client, which says no `from`, is refused in like words.
The newest carry of the session it keeps, however long ago it was
ordered, is one from this machine, else `HERE keeps
no carry of that session from HERE as its newest, so it holds no
trees such a carry left; ask the machine it was last carried from`.
It doesn't see the session running here, else `HERE sees that
session running on HERE, so the trees its carry left there are in
use and stay`. And it sees the session running on `from`, else
`HERE doesn't see that session running on FROM now, so it lets none
of its trees go as FROM asks; ask again once it does`. The carry's
`to` isn't compared, since a session carried on since runs on a
third machine, and no line of an arrival is asked for, since a node
started afresh has none. An ask that names no session, one past
128 bytes, or a tree by no whole path or past 4096 is refused
before any of it is read, and a node run to settle no carries
refuses each. The log says nothing of a refusal, since whoever
reaches the socket chooses how often it asks; it says each ask it
honours, `FROM's node asks that ADDRESS's carry be settled now for
its session,` and `every tree it left` or `one tree of it`.

Then the node runs `pi-carry settle <quest> --session <session>`,
with `--tree <path>` where the ask names a tree, at once and
whatever line of the carry stands in `settles.jsonl`: an `arrived`
one, a `kept` one to be asked again, a `settled` one or none. Two
things refuse it there. A carry kept for good, by a `kept` line
without `again` or a session this node saw back, is `HERE keeps
that carry's trees for good (WHY); they stay until that session,
carried back to HERE, lets them go there itself`, with WHY cut to
58 characters so the way on is said whole. Carried back, the
session lands on those trees, its own again, and lets them go with
its tree tool. KNOWN WRONG: no ask from another machine lets a tree
kept for good go.
And a settling of the same carry under way, the day's or another
ask's, since two at once could each judge a tree the other lets
go: `HERE is settling that carry now, or lost a settling's answer
and asks it again once its node starts afresh; ask again in a
minute`. An ask of the whole carry keeps the line the day's
settling would, so the day's doesn't ask again what was answered,
but never over a `settled` line, which stands for good; an ask of
one tree keeps no line, since it says nothing of the carry's other
trees.

The answer is `{"Settled": {"trees", "scratch", "let"}}`. `trees`
holds each tree `pi-carry` spoke of, in the order it judged them,
as `{"path", "did", "why"}`: `did` is `let go`, `gone` where it
was gone already, `stays` where it is no worktree to let go, or
`kept`, with `why`. `scratch` holds each temporary folder of the
carry's hypha it spoke of, the one in its scratch folder and one
that lies apart from it alike, as `{"path", "did", "bytes",
"why"}`, `did` being `let go`, `listed` or `stays`, and is left
out where it spoke of none. `let` is how many trees it let go.
A `did` this build doesn't know, as a `pi-carry` of a later build
may say, is answered as it was said where it is a word of 64 bytes
at the most that holds no control character: the tree or folder is
settled by the time the word is read. Each `why` is said with no
control character as itself and cut to 240 characters, and a line
of a tree or a folder this build can't read, or whose `did` is no
such word, is left out, the log saying how many. Where
`pi-carry` settled nothing the answer is a refusal that opens with
the machine and says which: it didn't run, a signal ended it, it
refused the ask as put, exiting 2 or 64 as one from before `--tree`
does and as it does of a tree the carry's done file doesn't name,
it let nothing go, or it ended saying nothing it settled. The why
`pi-carry` gave is quoted last and cut to 240 characters, so the
way on, where the refusal says one, stands whole before it.

The session's node hands on an answer only where it is a `Settled`
of 1024 trees and 1024 folders at the most, each path within 4096
bytes, each `why` within 1024 and each `did` it doesn't know a word
of 64 bytes at the most, as above. Such a `did` it hands on as it
was said, so a session whose node is the older reads what a machine
of a later build did, and no ask that was carried out is refused.
An answer that says more is `MACHINE answered more than a settling
says, past 1024 trees or folders or a why past 1024 bytes, so HERE
hands none of it on; look at what trees stand there before asking
again`, and any other answer `MACHINE answered what is no
settling's answer, so HERE can't say what it let go; look at what
trees stand there before asking again`. KNOWN WRONG: that first
refusal names neither a path past 4096 bytes nor a `did` that is no
such word, though it is said of an answer that holds either. A
refusal is handed on in the words of the machine or the link that
refused, with no control character as itself and cut to 480
characters. A node from before this word answers `Settle` and
`SettleAsked` as it answers any line it can't read.

### A Node Asks the Landing Machine to Lay a Pass Ahead

A session's scratch is sent ahead of its carry to the machine it
will land on, in passes, while the session runs, so the carry
brings only what changed since. The parts of a pass lie on the
landing machine until `pi-carry ahead` lays them into a folder of
the harness's own beside the scratch, and no session of that id
runs there to run it. So what sent the pass asks its own
machine's node, which asks the landing machine's node over their
link, and that node runs it. The same road, saying `drop`, takes
away a pass no carry will follow.

The ask is `{"LayAhead": {"quest", "session", "to", "drop"}}` at
the node's own socket, the first ask of a connection of its own;
the worker socket serves none. `quest` is the hypha by its id,
`session` the session the pass was sent ahead of, `to` the landing
machine, and `drop`, left out where it isn't asked, has the
pass laid there dropped and none laid. An ask that leaves one of
the three names unsaid is refused as a line the node can't read.
The node asks only for a session its own record holds as standing
on this machine, else `HERE doesn't hold that session as standing
here, so it asks no pass laid ahead of it; ask it of the node where
that session runs`. It asks for any such session where its asker is
judged the person's, as the end of a link their login runs is, and,
on a machine no person works on whose sessions run as an account of
their own, a process of the node's account that nothing marks as a
session's, as the end of a link is read; a session it proves the
asker to be is asked for alone, so one session has no other's pass
laid or dropped:
`HERE asks a pass laid ahead for the person, its node's own
programs, or a session of its own scratch, and this asker is none
of them; ask it as the session whose scratch went ahead`. It asks
no machine by a name that is empty, past 253 bytes or holds a space
or a control character, nor of a hypha or a session that isn't a
folder's name of 128 bytes at the most, `HERE asks no machine to
lay a pass ahead by a name that is none or past 253 bytes, or of a
hypha or session past 128 or by no folder's name; name the machine
the pass went to, its hypha and its session`; nor of itself, `HERE
is the machine that session runs on, so no pass lies here ahead of
it; name the machine the pass went to`. A hypha's name is letters,
digits, dashes and underscores, and a session's those and dots,
neither opening with a dash or a dot, so neither reads as an option
nor leads out of the folder it is joined to.

The node hands the ask to the link that reaches `to`, which
carries it as `LayAhead` (A Link, frame 49) with the `fence` this
node reads the session running in, never one the asker says, to an
end that hands its own node `{"LayAheadAsked": {"quest", "session",
"fence", "drop", "from"}}`, `from` the machine its link proved. A
laying takes seconds to minutes, so the answer is waited on with no
bound of its own: what ends the wait is the run's end on the
landing machine, or the link's. An ask no link took is answered at
once,
`HERE asked nothing, so no pass was laid; ask again once a link
reaches that machine: WHY`. One a link took and dropped is asked
again as a link takes that machine's asks, which joins the run the
first began there and starts none; the log says `an ask to lay a
pass ahead lost its link to MACHINE unanswered and a link reaches
it again, so it is asked again, which joins what runs there`. No
clock asks it again. Where no link takes that machine's asks within
150 seconds of the drop, the time a machine whose link went goes on
counting as linked, or three asks each lost their link, the asker is
told `HERE heard no answer to its ask and no link held to MACHINE
for it, so the lay may be running there; ask again once a link
reaches it, which lays nothing twice: WHY`, so a link that drops
under a run answers an `Err` and never silence. An end from before
this word is asked nothing, `OTHER runs a node from before this
ask, so it was asked nothing and laid no pass; send nothing ahead
and carry without a pass`, and a link here from before it is handed
nothing, `OTHER's link here is from before this ask, so OTHER was asked
nothing and laid no pass; send nothing ahead and carry without a
pass`.

The landing machine's node honours the ask by what it reads itself,
and by no word of the asker's but the hypha, the session and the
fence. The asker is the end of its link with `from`, proved as an asker
that relays a start is, else `HERE lays a pass ahead only as the
end of its link with the machine that asks, and this asker isn't
proved that end: ask it of the node where that session runs`; a
client, which says no `from`, is refused in like words. The hypha
and the session are named within their bounds, else `HERE takes no
ask to lay a pass ahead that names no hypha or session, or one past
128 bytes or by a word a folder can't be named by: name both, each
a folder's name of 128 bytes at most`. No hold whose holder runs
names the session, no start of it is in hand or waits its turn,
and it neither runs nor is parked here, else `HERE reads that
session as standing here, or a start of it in hand, so it has
arrived and no pass is laid ahead of it: send nothing ahead`, which
refuses a drop too: a session that arrived holds its scratch as its
own. That a session of that id ran here once and left refuses
nothing, since it may land here again. And the hypha is shared here
with `from`, else `HERE lays no pass ahead for FROM, whose hypha it
doesn't hold as shared with it; send nothing ahead until it is
shared: WHY`. The log says nothing of a refusal by who asks, by a
name or by a session that stands, since whoever reaches the socket
chooses how often it asks; it says each run it begins, `FROM's node
asks that a pass ahead of its session be laid here` or `FROM's node asks
that its session's landing here be dropped`.

The node keeps a book of the passes it laid ahead, one file beside
its record of carries, `laid-ahead-REALM.json`, a list with one
`{"quest", "session", "from", "fence", "at", "since", "bytes",
"failed_at"}` for each session: the hypha, the session, the machine
that asked, the fence its last pass ran in, `at` when its first
pass was laid, `since` when an ask last named it, the `bytes` its
passes said they laid, added up, and `failed_at`, left out where
nothing failed, when the node last tried to take it away and
couldn't. The file is made by the first lay a machine honours and
is read and written only as such an ask is honoured, by no clock:
written whole beside itself, flushed to the disk and moved into
place, so a machine that stops hard keeps the book it had or the
one it wrote. An entry of it whose hypha, session or machine no ask
could have named is read as not there, so nothing is run for it.
It reads nothing
`pi-carry` keeps of a pass, which is another account's where
sessions run apart. An ask is written there before anything runs
for it, as naming its session's passes, and a pass is laid only
where it could be written: one the node kept no word of would never
be taken away. So a book that can't be read or written refuses a
lay, `HERE lays no pass ahead, since it couldn't write down that it
laid one and so could never take it away; ask for it again, or
carry the session with no pass: WHY`, and one that keeps 512
sessions' passes refuses the first pass of another, `HERE keeps the
passes laid ahead of 512 sessions and lays no more until one is
followed or dropped; drop a pass ahead no carry will follow, or
send this one to another machine`. Neither refuses a drop. What a
book that can't be read costs is every pass ahead on that machine
and never a carry, which goes with no pass. A pass ahead dropped is
forgotten, as is a session's first pass whose `pi-carry` never ran.
A lay for a session that arrived in its kept passes and left begins
them again, `at` that ask and with no byte: what was laid before is
that arrival's own scratch.

A lay is weighed against this machine's disk, and a drop never
is. The bulk road counts the pass before its first part lands
(The Bulk Road, The Disk), so the parts that lie here are counted,
and what laying them adds is one part, each being taken away as it
is laid. But parts may lie a while before their lay is asked, and a
disk fills meanwhile. So the node takes the largest file named
`<session>.ahead.<pass>.<n>.tar` in `<scratch>/<quest>/bulk/<from>`,
where the bulk road lays what `from` sends of that hypha, each piece
of that path opened by its bare name through no link, reads how
full the disk under the scratch is, and lays nothing where the
bytes in use and that part would pass 63 hundredths of the disk:
`HERE's disk is N% used, and the B bytes one part of a pass ahead
adds would take it past 63%; drop that pass ahead and send it to
another machine, or carry the session with no pass`. A disk that
can't be read lays nothing, `HERE lays no pass ahead, since how
full its disk is couldn't be read; ask for it again, or carry the
session with no pass: WHY`. Where no such part lies there, as for a pass
that stands and is asked laid again, the lay adds nothing and the
disk is not read; a machine that keeps no scratch weighs none. The
log says the run it begins only once the ask is written down and
weighed.

An ask it honours has the node run `pi-carry ahead <quest> --session
<session> --from <from>`, with `--dropped` where the ask says `drop`,
and never as its own account: through the words this machine
declares for a run in the session's fence, the login shell inside
it, as a run asked of this machine goes, told the `tmp` of the hypha's
scratch as its temporary folder and no session. The fence is the one
the ask says, raised to what this node's own book of starts says that
session ran in here, and to the agent fence on a machine whose
sessions run as an account of their own, where only a fence's
launcher drops a run to that account; a session in no fence on a
machine whose sessions are the node's account has it run in no
fence. A
machine that declares no words for that fence runs nothing, `HERE
lays no pass ahead, having no way to run its pi-carry in that
session's fence; send nothing ahead: WHY`. One run goes for a
session at a time. A second ask of the same thing joins the run in
hand and is answered what it answers, and an ask of another thing,
a drop beside a lay, waits for that run's end and runs after it;
the log says `FROM's node asks of its session's landing here while a
run for that session is in hand, so this ask waits on that run's
end`. Nothing bounds the run. What `pi-carry` writes to its
standard error goes to the log a line each, `pi-carry ahead of
SESSION says: LINE`, cut to 480 characters.

The answer is `{"LaidAhead": {"pass", "no_scratch", "whole_next",
"dropped", "files", "bytes", "why", "trees"}}`, each key left out
where it says nothing, read from the first line `pi-carry` wrote
that is JSON of a `kind` it knows. `pass` is the pass that stands
laid whole, with the `files` and `bytes` it held: an `ahead-laid`
line that exited 0. Where that line says `bare`, `pass` is a pass
with no scratch, which names trees and holds nothing of the
scratch: `no_scratch` is true, no files or bytes are said, and
whichever pass stood there stands unchanged, so nothing of the
scratch stands laid by it. A line is read for `bare` before
`whole`, since such a pass says it isn't whole. `trees` is what the
line says under `trees`, what cutting the session's trees ahead
came to, handed on as the JSON it is on a pass laid, one with no
scratch and a drop alike; one past 2048 bytes as written is
`{"not": "what came of its trees is past the 2048 bytes handed
on"}`, so a cut that came to something never reads as none.
`dropped` is true where an `ahead-dropped` line exited 0. `why`
says why no pass was laid, in `pi-carry`'s words of a `failed` line
that exited 1, with no control character as itself and cut to 240
bytes on a character, and `whole_next` is true where that line says
`wholeNext`: only a pass that holds the scratch whole can be laid
next. A pass laid but for files it left out is no pass that stands:
`why` says `pass N was laid but for files it left out, so it
doesn't stand whole`, with `whole_next`. A `pi-carry` that exits 2
or 64 is `HERE's pi-carry refused the ask as put, exiting CODE, so
no pass was laid: send nothing ahead until its pi-carry is a build
that holds this ask`; one that says nothing an answer is made of,
`HERE's pi-carry laid no pass and didn't say why, ending CODE: ask
again`, CODE being 128 and the signal's number where a signal ended
it; and one that couldn't start, `HERE's pi-carry didn't run, so no
pass was laid; ask again once it does: WHY`.

The asking node hands on an answer only where it is a `LaidAhead`
whose `why` is within 240 bytes and whose `trees`, as written, are
within 2048. One that says more is `MACHINE answered more than a
lay says, a why past 240 bytes or trees past 2048, so HERE hands
none of it on; ask again, which lays nothing twice`, and any other
answer `MACHINE answered what is no lay's answer, so HERE can't say
what it laid; ask again, which lays nothing twice`. A refusal is
handed on in the words of the machine or the link that refused,
with no control character as itself and cut to 480 characters. A
node from before this word answers `LayAhead` and `LayAheadAsked`
as it answers any line it can't read.

A pass laid stands on the landing machine as a second copy of its
scratch until its session arrives or the pass is dropped. A session
that ends where it runs, or whose machine is lost, does neither, so
the node that laid the pass takes it away. As it honours an ask to
lay or to drop, whichever machine's and of whichever session, once
the asker is proved, its names read, its session read as not
standing here and that ask answered, it reads its book for
each other session's passes that no ask has named for a day, and
runs `pi-carry ahead <quest> --session <session> --from <from>
--dropped` for each, as a drop asked of it runs: through the words
this machine declares for the fence the book keeps, raised as a
lay's is, so as the account its sessions run as and never as the
node's own where the two differ. A machine that declares no words
for that fence runs nothing and forgets nothing. The asker waits on
none of it: the taking away runs apart from the ask that set it
going, one at a time on a node, and an ask honoured while it runs
begins no other. Four sessions'
passes at the most go by one ask; the rest go by the asks after
it. The log says `HERE took away the pass ahead of
SESSION that FROM sent, of hypha QUEST, B bytes as laid: that
session didn't arrive here, and no ask named the pass since TIME,
over a day`, B being what its passes said they laid. No clock looks
for them: the
day is read at an ask, so a machine nobody asks holds what it held.

It takes away none a session arrived in. A session of that id that
stands here, or has a start in hand, a hold or a turn here, or that
was present here or carried on from here since its first pass was
laid, holds what was laid as its own scratch: the book forgets it,
nothing runs, and the log says `HERE forgets the pass ahead of
SESSION that FROM sent, of hypha QUEST: that session arrived here,
so what was laid is the session's and is not taken away`. A pass
whose session stands here, or was present here since the pass was
first laid, is forgotten by the next ask honoured, however lately
an ask named it. That is
read inside the session's turn, right before the
word runs, so an ask of that session waits on the taking away, and a
run in hand for it, which names it, leaves it alone. Where the
record of carries can't be read, nothing is taken away or
forgotten, `HERE leaves the pass ahead of SESSION that FROM sent, of
hypha QUEST as it stands, B bytes as laid: its record of carries
couldn't be read, so whether that session arrived isn't known, and
an ask a day on reads again: WHY`. The node keeps word for thirty
days of a session that was here, so a pass first laid longer ago,
which nothing says a session arrived in, is left as it stands, and
the log says so once a day at the most: `HERE leaves the pass ahead
of SESSION that FROM sent, of hypha QUEST as it stands, B bytes as
laid: it was first laid TIME, longer ago than HERE keeps word of a
session that was here, so whether that session arrived can't be
told; only a drop FROM's node asks takes it away`. A drop that
fails leaves the pass kept, `HERE couldn't take away the pass ahead
of SESSION that FROM sent, of hypha QUEST, B bytes as laid, which
that session didn't arrive in and no ask named since TIME, over a
day, so an ask a day on tries again: WHY`, and no ask inside that
day tries it again.

So the machine a session runs on asks a lay of each pass it means a
carry to follow, one that stands here too: the ask lays
nothing twice and names the pass anew. A session whose scratch
doesn't change sends no new pass, and one whose pass went unnamed
for a day finds it taken away: a lay asked after that answers why,
with `whole_next`.

A pass dropped may leave its hypha held here for nothing. A machine
that takes a pass ahead of a hypha it holds nothing of holds the
hypha on `from`'s own word, one of the 32 it holds on one machine's
word. So once a drop, one `from` asked or one this node ran by
itself, answers that it dropped, the node asks its share to let the
hypha go, in a task apart from the drop's own ask. The share lets it
go where nothing stands of the hypha here but what a pass leaves:
the mark of that word, the ahead files in `from`'s own folder of the
handover, and folders that hold nothing. The node asks only where
its book keeps no other session's pass of that hypha from that
machine, since each ahead file there goes with the hold. Where the
share holds more of the hypha, it stays held and the log says what,
`carry: QUEST is held on FROM's own word still: this machine holds
WHAT`.

KNOWN WRONG: a node whose state folder is lost keeps no word of the
passes it laid and takes none of them away. A start of the session
that comes while its drop runs is kept from the folder only by what
`pi-carry` holds of it while it places or drops one. A session whose
ahead file crossed, with no part here and no lay asked, is in no
book: a drop of another session's pass of that hypha and machine
takes its ahead file with the hold, and its next pass sends the file
again. A letting go the share couldn't end is asked again only by
the next drop of that hypha and machine.

KNOWN WRONG: the node reads that the session neither stands nor
starts here once, before the run, and holds no start of it behind
that run. A carry of that session that arrives while the run is in
hand starts beside it, so a drop asked as the carry was ordered can
take the pass ahead away under the session that lands on it. What
keeps the two apart is whoever asks: it asks no drop of a pass ahead
it has ordered a carry to follow.

### A Node Asks the Machine a Session Left to Take Its Scratch

A carried session leaves its scratch on the machine it left, and
that machine is never told that what it sent was laid where the
session landed, so a settling lets the carry's trees go and the
scratch stays until its hypha ends. The machine landed on knows:
the harness there writes the session's arrival file,
`handover/outbox/<session>.arrival.json` in the hypha's scratch
folder, which says `"whole": true` once all the session was sent is
in place. So that machine's node asks the node of the machine left
to take the scratch, handing the file. No session and no client
asks it.

At each minute's look the node reads that file of each arrival it
holds from another machine, where its own book says that machine
relayed the arrival here with the carry kept and a link reaches
that machine. The file is read only as a plain file reached
through no link, of 262144 bytes at the most, that is an object
saying `whole`; any other is passed over until it is one. The file
is a session's words, so it is handed on only where a carry of that
session to that machine would take nothing unshown off a person's
machines; where it would, nothing is asked, and the log says once a
writing of the file `the scratch SESSION's carry left on MACHINE is
asked taken of no one: its arrival file may not leave this machine,
so that scratch stays until its hypha ends`.

The node hands the ask to the link that reaches the machine left,
which carries it as `SettleLanded` (A Link, frame 50) to an end
that hands its own node `{"SettleLanded": {"session", "arrival",
"from"}}`, `from` the machine its link proved. The answer is waited
on thirty minutes. An arrival is asked of once as its file turns
whole, again at each new writing of the file, and once more as
another link reaches the machine left. An ask that took no scratch
is made again a minute on and after that at twice the wait each
time, an hour at the most, and sixteen times in all of one writing; one
refused because that machine's node, its end or the link here is
from before this word is asked again only over another link. Asks
go one at a time, in the order of their sessions' ids. The log says
each ask's end and never the file: `the scratch SESSION's carry left
on MACHINE is taken, at ask N: WHAT`, `isn't taken, at ask N of 16
at the most: WHY`, or `isn't taken at ask N, the last this node
makes of it, so it stays until its hypha ends: WHY`. WHAT is how
many entries were let go, their bytes, how many were kept and why
the first of those stays; WHY opens `nothing was asked:` where no
link took the ask and `no answer was heard:` where it went and its
link dropped or thirty minutes passed. KNOWN WRONG: what the node
keeps of having asked is in memory alone, so a node started afresh
asks again of each whole arrival it holds, sixteen times at the
most, and a scratch not taken by its last ask stays until its
hypha ends. KNOWN WRONG: a machine that is no worker writes no
such file, so nothing is asked for a session that landed on one.

The node asked honours the ask by what it reads itself, and by no
word of the asker's but the session. The asker is the end of its
link with `from`, proved as an asker that relays a start is, else
`HERE takes the scratch a carry left only as the end of its link
with the machine that asks, and this asker isn't proved that end`;
so a machine whose sessions run as its node's account, which proves
no end, takes none. The ask names a session within 128 bytes and
hands an arrival within its bound, else `HERE takes no ask to take
a scratch that names no session or one past 128 bytes, or hands an
arrival past 262144 bytes`. The arrival says `"whole": true`,
else `HERE takes no scratch on an arrival that doesn't say it was
laid whole; it is asked again once that session's arrival file says
so`. The newest carry of the session it keeps is one from this
machine, refused in a settling's own words
where it isn't, and that carry left for `from`, else `HERE's own
record says that session left for another machine than FROM, so it
takes none of its scratch as FROM asks`. It doesn't see the session
running here, else `HERE sees that session running on HERE, so the
scratch its carry left there is in use and stays`. And it sees the
session running on `from`, else `HERE doesn't see that session
running on FROM now, so it takes none of its scratch as FROM asks;
it is asked again`. And since the scratch is the hypha's, it sees
no other session that says it extends the carry's hypha running or
parked here, else `HERE sees another session of the same hypha
running on HERE, so the scratch that carry left there is in use
and stays; it is asked again`. A carry kept for good, and one a
settling or another taking holds, is refused as a settling asked
is. The node reads nothing else in the arrival, which is a claim:
the harness holds it against the done file this machine's own
carry wrote. The log says nothing of a refusal; it says each ask
it honours, `FROM's
node asks that the scratch ADDRESS's carry left here be taken: its
session landed there`. KNOWN WRONG: a scratch whose session was
carried on from `from`, or ended there, before the ask was honoured
stays until its hypha ends. KNOWN WRONG: where the session is seen
is read once, before the run, and nothing holds an arrival behind a
taking, so a session carried back here while its scratch is being
taken lands under the run.

An ask it honours has the node run `pi-carry settle <quest>
--session <session> --landed`, the hypha and the session its own
record of the carry says, with `{"on": FROM, "arrival": ARRIVAL}`
on its input. It runs as a session in no fence does, through the
launcher the machine declares for one and never as the node's
account: where sessions run as an account of their own the node's
can't empty what a session made, and a fenced run sees none of the
machine's processes, so it couldn't tell a folder one stands in. A
machine that declares no such launcher takes nothing, `HERE couldn't run
its pi-carry as its sessions' account, so nothing of that scratch
was taken; it is asked again. It said: WHY`. No line of the day's
settling is kept, since no tree is touched. Where the run took the
ask as put and ends on a `record` line of the session, the node
keeps what it said in `carried-whole.jsonl` as a settling's is
kept; where it says none, no line of the carry is written there,
so what a settling said of the carry stands.

The answer is `{"Settled": {"trees", "scratch_left", "let"}}`,
`trees` empty and `let` nought. `scratch_left` holds each entry
right in that scratch `pi-carry` spoke of, which so asked says a
`scratch` line of each and of nothing else, as `{"path", "did",
"bytes", "why"}`: `did` is `let go`, `listed` where it would be
let go at the next ask, `stays`, with `why`, or `kept` where its
removal began and didn't finish. It is left out
where it spoke of none, and rows that can't be read, or more than
1024, read as none said. The scratch is taken where one row or
more came and each says `let go`. Where `pi-carry` ended with 1
and said no row, the answer is `HERE's pi-carry took nothing of
that scratch: WHY`; where it refused the ask as put, exiting 2 or
64 as one from before `--landed` does, `HERE's pi-carry refused the
ask as put, exiting CODE, so nothing of that scratch was taken; it
is asked again once HERE runs a harness that holds this ask. It
said: WHY`; and where it ended otherwise, `HERE's pi-carry ended
with CODE and said nothing of that scratch, so nothing is known
taken; it is asked again`. WHY, where a sentence here quotes what
`pi-carry` or the launcher said, is those words with no control
character as itself, cut to 240 characters with a mark where they
were cut, and said last. A node from before this word answers
`SettleLanded` as it answers any line it can't read, and takes
nothing.

### A Machine Easing Itself

A node run with `--eases` looks each minute at what its machine would
do to ease itself, judging only by what it reads, and does none of it
but where `--eases-carry` says to make its carries. It reads the
realm's balance as `mycelium balance --follow` does and holds what
is seen in most of the last ten readings. A machine kept lively is
over there once past its ceiling, as placement judges it, so it
carries to one with room though its queue names no limit it is past;
past its ceiling alone, it puts none to sleep. Once its readings have
said for ten minutes that its machine is over its limits, whether or not
another has room, it would put its sessions that wait to sleep where
they are while it is past its memory limit in eight of the last ten
readings and in the latest, since a sleep frees memory and needs no
other machine. A machine over on its processor alone puts none to
sleep, since a sleep eases a busy processor nothing. A lone reading
saying otherwise, between hot ones, breaks nothing, a sleep before it
or not, though nothing is done on that reading itself; a second in a
row starts the ten minutes again, as does a reading five minutes or
more after the lone one. While it is held over while another has
room, in the latest reading too, and the readings five minutes after
the first sleep of its spell over still say over, it would carry one
session to the person's ground in the cloud, or a worker whose
`declared` says `takes_carries`
and that the node names with `--eases-onto MACHINE`, once for each
(a worker's word is only its own, so one unnamed takes none),
with room in the watch and in the latest reading, straight away where
it put none to sleep; while none has room it
carries nothing. Nor does it carry to a machine a provider's link
lent, a made machine included, whose `declared` doesn't say
`starts_carried`, since a carry there is refused as it is asked
(Carrying a Quest); while the node keeps any such machine that would
take one from it, a made machine or a worker it names so, whatever that
machine's room, its reach or the age of its facts, it carries to none of
the person's own machines either, easing being there to move load into
the cloud, and says so after each session's own reason, naming the
first such machine by name and counting the rest. Sessions that wait
anew meanwhile sleep too without
putting the carry off, and once the five minutes are past they sleep
only where nothing is carried; while it is short of memory, one that
has never slept is never carried. It carries the smallest log first,
placed as any work is and onto ground as firm, ground that isn't left
out before placing: on the person's ground in the cloud first, a made
machine or a machine of theirs there, and only where none of it takes
the session, on the best of the workers, each named so placement lets it
take the work. It carries to none of the person's other machines, a
laptop or a Mac, however much room one has and however the cloud
stands, easing being there to keep those light: where no cloud
ground and no worker takes a session it carries nothing, and the
look says once, after the sessions' own reasons, `NAME is one of the
person's own machines outside the cloud, which easing keeps light,
so no session is carried there` of each it left out so. Nor does it
carry to a machine, cloud ground or a worker, that hasn't said its
room within the three minutes placement hears one by, which can't
show a start would land there, or that is `cordoned`, which is being
emptied, so a session carried there would move twice: where those
are all there is it carries nothing,
and the look says with the rest, once of each, `NAME hasn't said its
room lately, so nothing shows a session carried there would start`
or `NAME is cordoned, so being emptied, and a session carried there
would move again`. The first is a backstop few machines reach: a
look places by no facts over two and a half minutes old, so a
machine gone quiet mostly reads as no machine with room first.
It is said where facts young enough to place
by carry a room's word over three minutes from the look either way,
or dated at no time that reads. A room read off the machine's own
login's record may be either: that record is a file a session there
can write, and its time is passed on as written. A machine within
another says its host's room, dated as its host said it, which may
be two minutes before the machine measured. A room its node
measures itself, as where it is told of a record another account
keeps, is dated as it is measured. Nor does it carry to a machine
that says more than seven tenths of its `work_disk` used, a byte
past counting as past, since a carried session writes on that disk:
the look says of each, with the rest, `NAME's work disk is more than
70% used, so a session carried there may find no space to write`. A
machine that says no `work_disk` is held by this to nothing: one
whose home and work are one disk, which placement judges by its
band, and one built before the key. A carry ordered to a machine by
name is held by it to nothing either. Placement lays `disk-full`,
as `never`, on a machine that says seven tenths of its work disk
used or more (the-socket.md), so one at seven tenths to the byte is
refused as the next sentence says, and so is a carry ordered there
by name. One that refuses outright, by
the cordon's key said as `never` or by any other, is refused in its
own words, as any taint refuses, whatever it would rather not. And
`no session runs on NAME`, said where the look has none to choose,
is followed by why each machine was left out or set aside; where
each session there was chosen within the day, which a look passes
over whether or not anything carried it, it says instead `no
session on NAME is one a look may choose, each of the N it chose
within the day being passed over`. Where the node makes no carry,
one it chose never left, so a look chooses it to carry no more
within the day and still puts it to sleep as any waiting session,
though a made machine's look puts none to sleep; a
node that makes its carries hands a look none it chose since it
started, but one whose carry it refused before keeping it, which is
asked again as below. A node remembers what its looks chose only
while it runs.
Started again, it hands a look each session still here as any
other; of one its lines of the day say it chose, a carry made or
only said, a look weighing it says `ADDRESS moved within 24 hours`,
unless they say the carry was refused before it was kept. Made machines
and workers alike are
ranked as placement
ranks machines it heard: within its limits, then over one, then
saturated, and in each, one kept lively after one that isn't; then
the most headroom, then by name. That order is among the machines
one step weighs, and the steps keep theirs: the best of the person's
ground in the cloud takes a session before any worker, saturated or
over a limit though it be, easing being there to load the cloud, and
the reason then says how it stands. After that the reason says why
each machine tried before the one that takes it refused, each quoted
on one line and cut to 200 characters: eight of them at most, and no
more than leave the reason one a made machine takes of a session's own
arrival, 1024 bytes with no control or format character, the rest
counted. A carry whose reason such a made machine would refuse whatever
it names is not chosen, and the look says why. A worker takes no strict
session, its strict fence being its own word, and one that leaves
takes none, since a carried session lasts. A session in a turn,
on the person's screen (its presence says `"screen": {"focused":
true}` of a window in their focus, or `false` with the `since` it
left, which still counts as on it for ten minutes; saying nothing, only
a host named as in the background says not, or its being parked in no
host, where a park leaves no window in their sight, or, of one no
host runs that a holder of this machine holds, what that holder
counts of the terminals joined to it (`joined` and `unjoined_since`
below, a window of the person's being such a terminal): none joined,
and none ever or none for ten minutes, says not; none joined for
less still counts as on it; and one joined, or a holder that counts
none, leaves it untold; and whatever it
says, one parked in no host whose holder doesn't keep it parked, its
program started again or its pi yet to go, can't be told to be off
it), written in by the
person
(its presence says
`"driven": true`, and only `false` says not), holding a lease
or a heavy run, or whose quest runs elsewhere too stays. So does one
it can't tell any of these of, and one parked that neither a holder
nor a host keeps, since nothing would wake it to be told.
A session whose presence says
`"refusesCarry": "WHY"`, a line of its own words for why it would
refuse a carry to a made machine, as one holding a tree no made machine
takes, is carried nowhere by a look, which says its words and counts no
carry for it; said in any other shape but `null`, it can't be read,
which keeps it too: an empty or blank line, and `false`, are such
shapes. Where `"refusesCarry"` is absent or `null`, a look reads
`"refusesRooms"` in the same way, and where it says anything, not at
all. So a session that would refuse none says neither key, or `null`
under each it says.
A node that reads `"refusesRooms"` alone weighs a session saying
only the other as one that said nothing, so a harness says
`"refusesRooms"`, alone or beside the other, for as long as its
session can stand on such a node.
It is still put to sleep as any is, so on a made machine, whose look
puts none to sleep, a look eases its machine by it in no way.
A session waiting on a secret's release
or a password prompt waits inside its turn, so it stays as one in a
turn. What a session is part
way through is told only once its presence says `"leases":
{"background": true}`, its harness keeping a lease for each background
run. After a carry it would carry none for five minutes, nor while a
carry it made to ease itself is still ordered or carrying, by the
carries kept here, since neither machine's readings say what that
carry eased until it lands; one ordered half an hour ago stands stuck
and holds nothing, nor does one its session refused as it was told,
while the node runs on. Nor would it carry to a machine where a
carry this node made failed at its `start` or its `answer` within
the half hour before, by when the node last kept the failure in
the carries kept here, or by when the carry was ordered where that
line says no time that reads: no session started there, or none
was seen running there, so the next would fare the same. A start
the made machine refused in so many words, or answered began no session,
holds as any failed start does, though its session runs here
again. The node keeps a start that began nowhere by one step,
`start-unsent`, whoever refused it, so the line's `"where"` tells
them apart: one that arose `"here"`, which this node refused
before it asked any machine (the person's stop of agents' starts,
the limits pacing them), holds no machine and blames none. It holds
every carry of the look instead, wherever the next would go, for a
half hour of its own from when the node kept it: the stop or the
limit refuses the next as it refused this one while it stands, and
each try closes a session here only to begin it here again. The
look says so of this machine, and of no other. One `"unplaced"`,
which this node's placement answered nowhere (a made machine it reads as
gone, as stale, or as full by its own count), holds the machine
its carry named and no other, as a start refused there does:
placement answered for that one machine, so the look carries to
another that takes one. A carry a made machine's maker asks of that made
machine is kept by the node's own name: it asks nothing of these holds,
and its failure begins or lengthens one as a carry the look chose
does. A `share` holds that machine only
where its line says the failure arose `"there"`: the machine never
came to hold the handover, so the next would wait as long and
start here again; the look says the carry failed at its share. A
share that arose `"here"` holds nothing, as one that says nothing
of where.
Its look says so of that machine where it carries nothing,
and carries to another that takes one. The carries kept are read
at each look, so a node started again holds the same from its
first; the failure holds its half hour though the session be seen
there after, and a line dated ahead of the look's clock holds
until its own time and the half hour. A carry that failed at its
`push` or its `close` holds no machine, nor does a share that says
nothing of where, nor a carry whose step went unsaid (`unsaid`),
nor one refused before it was kept, which keeps no failure, nor
one ordered more than a day before the look, which the look reads
no more. It would carry at most 48 in a day, or as
many as `--eases-carries-a-day N` tells it, none where that is 0;
the five minutes after each carry hold whatever it is told, so no
count buys more than twelve an hour. Its log says the count its looks
run on once it eases, which is once the carries kept here and its own
lines are read, and whether it makes its carries or only says which.
A carry it only said counts within the day as one it made, so a node
told a small count after a day of only saying may carry none at
first. A build older than the flag refuses it and ends, so name it
only once every build the machine may start, one it is pointed back
to included, knows it.
A node told `--eases-onto-file FILE` carries only onto the machines
the file names, a name a line past blank lines and those opening `#`,
each as a worker named by `--eases-onto` is, and onto no other,
the person's own among them: so a machine lent to work sheds onto
the others lent as it is, and is told which as they come and go. A
machine of the person's own outside the cloud takes none though the
file names it. The
file is read at each look, and trusted as the links file is: it is
refused where it isn't a plain file, another user than the node's or
root owns it, or its group or anyone may write it. While it can't be
read, or names no machine, the node carries nowhere. Its log says
what the file names, or why nothing is carried, whenever that
changes. What a look keeps still reads the realm whole. Write the
file whole by renaming, since a look may read one part-way written,
which only leaves machines out until the next. An older build
refuses this flag as it does that one.
A session moved
by anyone stays put for a day, by the carries kept here, and nothing
goes to a machine a session came from within the hour, nor to a Mac
whose node doesn't say `fences_held` (see The Socket), since the node
starts what it carries in the agent fence at the least, nor, but
for a strict session, to a Mac whose `declared` says
`pi_fences_itself`, since pi lifts that fence there. A strict
session goes only to a machine that says its `system`, from one that
says its own: one that names none is a node from before this, and
what can't be told can't be judged. It goes to a machine of another
system as to one of its own, though a Mac's strict fence reads more
of the home folder than Linux's. A made machine's node takes a
session by the session's own word, so its carry is judged as one
asked and goes only within its system. Known wrong: a session
carried to another system lands under that machine's own strict
fence, and nothing weighs the difference (see A Node Tells a
Session to Carry Itself).
Nor does anything go to a machine whose facts are too old to place by
(the `stale` flag: past 150 seconds, or saying no time they were
measured at or one further ahead than that), since it may have filled
up since it was heard, or its link may be down. The time is the
machine's own word, so the flag bounds how far from now a machine says
its facts are, not how long ago they were measured: facts dated ahead
read fresh for the five minutes around the time they say, whenever
that comes, and are stale before and after.

Each choice to sleep or carry, each change in why it does nothing, and
the same reason again ten minutes after a line last said it, is a JSON
line in the state folder's `eases`, a file each day of at most 8 MiB
but for carries, the folder its owner's alone. Each line
holds `at`, `would: true`, `choice` (`nothing` with `why`, `sleep`
with `sessions`, or `carry` with `session`, `to` and `why`) and the
`reading` it was chosen by. A sleep made only because no carry could
go adds `why`, why none of those already asleep was carried. A
carry's line adds `holds`, what the
session's own process holds where it has one: `memory` resident in
bytes, and `cpu` in cores over the last ten minutes. What it would
have done counts in its memory, and a carry in its lines too, so a
session it would have put to sleep counts as asleep, and one it would
have carried as gone. Nothing reaches the record of carries.

Run with `--eases-carry` too, the node makes each carry it chooses,
onto ground as firm as any carry it tells,
by `node@<machine>`, its own name, never the person's.
The session is found by its address: the one
session here by its address, in capitals, and not in a turn. Its
quest is the one open quest the quests' record holds it in, never
what its presence claims; where the record is unread, holds it in
none or several, names it by more than letters, digits, dashes and
underscores, or names another than the quest its presence claims,
it isn't carried, each said apart. A made machine is started serving no
quests' record: its node reads for itself the machine that made it,
by a record that bears no mark of having been kept on an end's
first word (`said-made-by`, A Shared Quest) and with what its
machine declares read as a worker's, and its sessions run as another
account than the node. A machine that keeps its maker on a first
word, marked so, or keeps no record of one, is no made machine here; a
record that names no machine reads as none kept. One marked is a
made machine only once a hand that knows its maker checks the record's
name and takes the mark away with the node stopped (A Shared
Quest), the rest holding. A record a build older than the mark
kept on a first word bears none, and reads as laid here too. Its
node takes a session by the quest the session's presence says, a quest's
id: only a session whose hold is the node's own word, only of a quest
the made machine shares itself, only to a made machine its maker said
was given that quest, as of a carry a program asks, only to one with
room for it, and with none of that quest's own trees. Where whether it
shares the quest, or what its maker said of the made machines beside it,
can't be read, no made machine is taken, and the log alone says why,
once each time the fault comes. The look leaves out a made machine never
given the quest, and one that doesn't say `arrives_fenced`, in the words
the carry refuses it by (A Session Carrying Itself), and tries the
next, and carries nowhere a session that says
no quest's id. This is the made machine's own word of what the made
machine beside would refuse: that made machine judges the arrival by its
own record, so a start may still be refused there. Any other node
serving no quests' record carries nobody. The
look judges a session's fence as the carry does, so one claiming
none, or looser than its process has shown, is never chosen to be
carried. On a made machine that fence is
the one its node started the session's hold in, or a stricter one the
session says or has shown, so a session in a hold its node says strict
or says no fence of, or in no hold of its node's, is neither chosen to
be carried nor carried. A sleep reads no fence, and a made machine's
look puts no session to sleep, as said below. Carries from here are
judged and kept one at a time. A session carried by anyone within the
day stays, whether this node kept the carry or another machine's node
told of it, and one whose carry was refused once it was kept
isn't chosen again within the day, across the node's restarts too,
and may be once the day is past. Its record
of carries keeps it first, with `by` and `asker` that name, the
session, its address and quest, `from`, `to`, `why`, a `source`
saying the node chose it by its own machine's reading, and that
`reading`; then the session's inbox is told `ordered-carry` with
`from` and `by` that name. Its line in `eases` then says
`would: false`, and where the carry was refused, `refused` says
why: one refused for ground no firmer, a machine not the realm's,
or a session no longer here is neither kept nor told, and one whose
inbox refused it stays kept. Its line says which, in `kept`: true
where its record was kept before it was refused, false where the
node refused it before trying to keep it, so nothing was written
and no session told; where the keep itself failed the line says
neither, since a write that failed may have left its line. One
kept still counts as one made, toward the five minutes, the day's
count and the day its session is passed over, since its order may
stand and be taken up later. One not kept was no carry: it counts
for none of the day, and its session is asked again once half an
hour is out, not a day on, though what refused it still stand
then. Its ask is still paced: none follows within five minutes, a
session not refused so within the day is asked before any that
was, and of those the one refused longest ago, so a session that
refuses each time holds back none of the rest and is asked twice
an hour at most. A refused line that says no `kept`, as a build
before the word wrote it too, counts as one made. It still puts no
session to sleep, so the sleep it would have made only delays a
carry by the minutes it waits to see whether sleeping eased it.
An orchestrator's order after the node's carry still stands, as
one order after another does. A session's
harness takes such a carry only from
its own machine's node, and lands it saying which node chose it.

The node then carries on the carry it made, as it does a session's
carry of itself: it waits for the session's done file in the
handover, shares its quest and asks its start on `to`. It asks as
itself, by `node@<machine>`, with no person's standing and no
orchestrator's: the start declares the `fence` its line keeps or one
stricter, never one looser than an agent's, is charged to the session
carried, and names no cell that asked it. It shows no session
unfenced, so a session that ran in no fence starts in the agent fence
where it goes, and one whose start in that fence `to` would refuse,
an unfenced one bound for a Mac whose node fences no held start, or
whose `declared` says `pi_fences_itself`, among them, is refused
before it is kept. Refused before it is kept too,
its line saying `kept: false`, is every carry of a node that shares
no quest, which reads no handover; every carry while the person's
stop of agents' starts stands on this machine, or whether it stands
can't be told, since that stop would refuse the start; every carry
of a quest a person stopped sharing here (`mycelium unshare QUEST`)
and nobody shared here by name since, which its share step would
share again; and a carry of
a quest to a machine a person took it back from here and gave it by
hand no more since, or where whether they did can't be told. Sharing
gives a made machine or a worker the quest to write, as any carry does,
and what a person took back from a machine stays back until a person
gives it; a carry a person or a cell orders shares as it did. That
is asked as the carry is chosen, and of the stop and the taking back
`mycelium unshare` keeps alone: a quest
taken back once its carry is kept is
still given by it, and one a person narrowed to read there is given
to write, as by any carry. The look leaves out, for an unfenced
session, a machine that would refuse its start in the agent fence,
and for any session a machine its quest was taken back from and a
machine made for another asker that agent-rooms doesn't name, and tries
the next; it leaves out every machine for a session whose quest a person
stopped sharing here, and chooses no carry while the stop of agents'
starts stands.
The made machine a session's own make booked is no such one: the node's
own carry takes its session there as a carry that session asks
does, and the start it asks there is placed as that session.
The look leaves out, for every session, a made machine its queue lent
whole to one run, as the made machine's `lent` says, in the words `tern
is lent whole to WHO until TIME, so it takes no session carried there
until then`, said once, and tries the next: the made machine
still declares that it takes carries, since that is its image's
word and the lending its queue's. A node passes a lending on with
its end held to no clock, so the look holds it to its own: one
whose end isn't ahead holds the made machine no longer. A lending whose
end is no time is passed on by no node, so none reaches a look, and
its machine reads there as lent to nobody.
The look leaves out too, for every session, a machine that holds
the sessions it holds at most, in the words `tern holds the 1
sessions it holds at most, so HARBOR isn't carried there`, and
tries the next. The node counts that as it places a start there:
by the larger of the sessions the machine holds live and those its
own node says it holds, the starts this node placed
there that its room doesn't show yet, and the most it declares or,
failing that, its make promised. It keeps none back for the
person, as a granted session's start does on a machine booked for
the person and not named in the file: the node's own carry is
refused such a machine first, as made for another asker. The count
is as of the look, and of the act, and holds no place there: a
start placed on that machine before the session's own is asked can
fill it, and the carry then fails at its start. The node's own
carry of a session
bound for such a machine is refused before it is kept, in the same
words: nobody asks that machine whether it has room for the
session, as the command of an asked carry does, so only the start
would say it is full, once the session had left. A made machine beside
is asked, once this refusal has passed and before its session is told,
whether it would let the arrival (`Weigh`, A Link), and that ask
weighs what proved the link, the command and whose word lets it,
and nothing of how many sessions the made machine holds.

The carry-on lives in the node's memory and waits an hour for the
session to leave. Where the node is stopped by then, the node
started again keeps the carry as failed once the session has left
and brings its session back here, as of any carry a stopped run
kept no end of (above). Where the session leaves after that hour
with the node running, the carry has failed by then and nothing
starts it: its work rests in the handover until a carry a person
runs starts it.
How the carry ended
is told to no session, since none ordered it: the log says it, and a
failure is kept beside its line as any carried-on carry's is, and
one that leaves its session closed is told, as any carried-on
carry's is, to the cell
that started its session, where there is one. A
session whose carry failed before any start was asked is brought back
here by the same node and asked to go on, where any carried-on
carry's would be: in the agent fence at the least, whatever it ran
in. It is no new seat, as a session a boot took is none (A Held
Session): its start tolerates every mark this machine declares to
keep new work off itself, so a machine marked so, as a made machine
about to be swapped is, brings its session back all the same, while what
its own record says a session there would lack refuses it as it refuses
any. Bringing it back is an agent's
start too, so it isn't brought
back on a machine that holds no agent's start in a fence, nor while
the person's stop of agents' starts stands. A stop only holds it
back: the node keeps beside the carry's line that its session is
owed that start (`held`), and the first look once the stop is let
go, by that node or one started since, brings the session back and
asks it to go on, for as long as the start is owed: no week from
when the carry was ordered ends it, as it ends the telling of a
failure owed no start. A bring-back the limits pace is kept so
too (`paced`, with `room`, the whole minute at or after when the
limits said there is room), and the first look at or after that
minute, by that node or one started since, asks its start again,
unless a stop of the person's stands then. Either is told as not
brought back, in the refusal's words with their ending left off:
that ending tells the start's asker to tell its orchestrator, and
the asker was the node. In its place the telling says that the
node asks again by itself, after the person resumes agents' starts
or from which minute, so nothing is asked of whoever reads it.
Where whether the stop stands can't be told, the refusal ends in
no such order and is told whole, the path and the fault with it;
after it the telling says that the node asks again by itself at
its first look after it can read that path and finds no stop
there, that making the path one that machine's node can read
mends it, which is for whoever keeps that machine to do, and that
no call of mycelium's does; and it ends by telling a session that
meets it to tell its orchestrator, as a finding.
The limits' refusal and the minute they have room are one reading
of the node's book of starts. Where no minute reaches the telling,
or one that is no time, the start is owed from the whole minute at
or after its refusal, kept and told as any the limits pace, and the
next look asks it.
One the stop refuses as it is asked is kept as owed again, until
the stop is let go, and one the limits refuse again is owed from
the minute they say then; neither is told to anybody twice. That
newer minute is kept in no line: the node holds it in memory, and
one started since reads the minute its record keeps, which is
past by then, asks once at its first look, and holds what the
limits say then.
One whose carry failed at its start is
brought back so too
where every start the carry asked began nowhere and its harness
knows that step (`start-unsent`, Carrying a Quest): so it is where
`to` was stopped after the share, and where `to` filled while the
session left and its node refuses the arrival before it begins it,
in the words of a start it doesn't take now. So it is too where
this machine's own node refused the start as it admitted it, before
it placed it anywhere: for the person's stop of agents' starts
here, made once the carry was kept, or where whether that stop
stands can't be told, or by the limits pacing agents. Not so one
asked again under a name an earlier ask went out by unanswered, or
under one the record of carries keeps as left unanswered since
this carry began: the first ask may have begun it there, so this
node's refusal of a later one proves nothing. A
whole carry asks a
start of the quest's own trees too, after those of the sessions it
told. Where it asked a start before that one and each it asked
began nowhere, the node asks the trees' start of no machine and
counts it as begun nowhere, so the session is brought back as
above and the trees stay in the handover: it is placed as any
start is, refused in placement's own words where this node's count
reads no place on `to`, and where placement gives it `to` it goes
to no link and weighs there no longer. Asked before any other start
of the carry, or after
one that doesn't read as begun nowhere, the trees' start is placed
as any start is until a start of the carry began. Where a start's
answer was lost or
says anything else, where this node refused it otherwise, as for a
session already coming back, and at any step after its start, it
is brought back by nobody, since a start asked may have landed or
another start of the session goes.

Run with `--eases-sleep FOLDER` too, the node asks the harness to
park each session it chose to sleep, rather than only saying so. The
folder is the harness's: for each session it writes a file named by
the session's own id, as its presence's `session` says it, holding a
line of `at` and `why` for whoever reads it, the file mode 600 and
written whole before it takes its name, never through a link. It
makes the folder mode 700 where it isn't there, and asks nothing in
one there that isn't this account's or that another can write in; it
changes no mode of one there. A session's harness reads only the
file named for its own session. The harness parks such a
session once it is idle and its own park rule holds, so one with
anything running, queued or waiting on the person stays awake, and it
takes the file back once the session wakes or closes. The node asks
for no session in a turn, none of another machine, none whose
presence names no id of its own or one another session it knows of
names too (a session it doesn't know of can't be told apart),
none whose id names more than letters, digits, dashes and
underscores, and none that neither a holder nor a host keeps, since
that is what would wake it. Nor does it replace a file of a session's
name that isn't an ask (a link, a folder, a pipe, a socket or
another's file), nor take one back, and opens none but a plain file;
such a session is refused for good. One there as it looks is caught,
not one made while it writes. It takes back what it asked once its
machine's readings have said for five minutes that it isn't past its
memory limit, however busy its processor, and as its easing task
ends; and as it starts, every file in
the folder that reads as an ask or a half-written one, since what
made an earlier node ask isn't known to hold, leaving any other file
there and saying in its log how many it took. It takes nothing from a
folder that links elsewhere, isn't this account's, or another can
write in. What it can't take back or can't read it tries again at the
next look, but for a start sweep refused whole, which its log says. A
reading whose time can't be told counts toward no five minutes. Only
sessions it asked count as put to sleep, so the next sleep waits its
settling only after one; a session whose ask couldn't be written may
be chosen again by three looks, then is passed over, like one refused
for good, until it is next seen in a turn. A session whose ask was
taken back may be asked again in a later spell
over. The sleep's line then says `would: false`, `asked` by each
session's record id to its own, and why each other was `refused`.
A node no longer run with `--eases-sleep` takes nothing back, so empty
the folder when dropping it, or start the node with it once more.

Whether its own machine is over it judges only from what the kernel
says, read afresh each look and kept in memory: the `some` `avg10`
processor, memory and I/O pressure in `/proc/pressure`, the memory
free in `/proc/meminfo`, the last minute's load in `/proc/loadavg`
and the cores in `/proc/stat`, and the memory of the groups its
sessions share, found by `/proc/self/cgroup` and
`/proc/self/mounts`. Over is the queue's lines judged by
the node: processor pressure of 70 or more on a machine whose load
is at half its cores or more, or memory pressure of 10 or more on a
machine with under a fifth of its memory free. The kernel's pressure
is machine-wide and counts a lane stalled at its own memory cap and
a run held to its share of the cores, so with memory free or cores
idle it is that lane's or that run's, not the machine's. A kernel
that says no load or no cores is judged on its processors by its
pressure alone.
A machine is over its memory too where a control group that every
session of its node runs below is spent. Such a group is the agents'
slice of the account's service manager the node runs under, that
manager's own group, or any group above it. One is spent where under
a fifth of its ceiling is left, the ceiling being the lesser of its
`memory.high` and `memory.max`, and all its work at once stalled a
tenth or more of the last ten seconds, the `full` `avg10` of its
`memory.pressure`. Sessions stalled together at such a ceiling are
crowded with most of the machine's memory free, and a session begun
beside them begins under it. A lane at a cap of its own fills none of
these groups. A session of the account can lower such a ceiling,
which crowds its sessions in truth; what a group uses and its stall
are the kernel's alone to write. A node under no account's service
manager reads none.
The queue's record, the store's facts and every presence are files or
words a session can write, so none of them moves that verdict. A
machine whose kernel says none of this, as a Mac's, whose files can't
be read, or which runs within another, whose kernel doesn't see its
host's work, is never over: it never eases itself, and its line says
its own pressure can't be felt. Every other machine's room, and so
whether it has room to take a session, is as its own node said it over
the link, from that machine's queue. The queue's record also still
names the sessions holding a heavy run, which can only keep a session
here.

A look weighs, beside the reading, the share of its machine's cores
its node itself measured busy as it looked. Where the machine's
pressure moves nothing and its looks have read half its cores busy or
more for ten minutes, it carries one session, chosen and paced as any
carry that eases it, to a machine that takes work, has room in the
reading and has fewer than half its cores taken as placement counts
them, and its line says `NAME over at load N with half its cores busy
since TIME while OTHER has room`. Short of the ten minutes its line
says, beside why it does nothing, `and half its cores have been busy
only since TIME, not 10 minutes`. One look that reads fewer busy keeps
the ten minutes running and carries nothing; a second on end starts
them again. It puts no session to sleep for its cores, and a machine
whose pressure can't be felt eases itself by this no more than by
pressure.

A machine with more work than cores waits no ten minutes. Where the
last minute's load is at the machine's cores, and its kernel says
that through half that minute some work waited on a processor or all
its work waited at once on memory, its node judges its processors
saturated and the machine over them, whatever its pressure of the
last ten seconds. A task asleep on memory it is kept from waits on
no processor, and is in the load. A task asleep on a disk, as a
large build's writes hold many, is in the load too and wants no
core, so a load of those beside idle cores says no machine over. A
machine whose kernel says no minute of either stall is judged by its
load alone, and its line says `with more work than cores by its load
alone`. At the second such look on end it
carries one session, chosen, paced and placed as one carried for busy
cores, and its line says `NAME over at load N since TIME with more
work than cores while OTHER has room`. At the first its line says,
beside why it does nothing, `and it has had more work than cores for
1 look, not 2 on end`; a look with less work starts the count again.

No look reads who leads a session: a session that another's presence
names in `orchestratedBy`, or whose hypha a record names over another
hypha, is chosen as any session is.

A node that serves a list of hyphae takes a session to carry by the
hypha the list holds it in. While it hasn't read the list whole, or
finds its file or folder not there as it was last read, though it be
there since, its carry would refuse every session, so its look
carries none and its line says why; a sleep is judged as ever. A node
that serves no list of hyphae carries none either, and says so, but
for a made machine's: a node that serves none, reads for itself the
machine that made it and runs its sessions as another account is one,
and takes a session by the hypha the session says it runs. A look on
a node that serves no list of hyphae asks no session to sleep, since
a made machine's node wakes a parked session for fewer lines than one
of the person's own machines does. The harness still parks an idle
session by
its own rule, and a session an earlier node asked to park stays parked
until something wakes it, since taking an ask back wakes nobody. Where
memory held short leaves such a look doing nothing, its line says
that it puts no session to sleep and why, whether or not a session
waits that a sleep would have taken, after why no carry went where
one was weighed, and a carry is judged as it would be, of sessions
that never
slept. Where its record of its maker can't be read, or names its
maker and the node doesn't read its maker by it (the mark, or what
its machine declares not read as a worker's), or its sessions run as
its own account, the node is no made machine and carries no session,
and the line says which. A record that names no machine reads as none
kept, and the line says only that the node serves no list of
hyphae.

A machine told to empty says where its sessions would go. It is told
by the mark `cordoned` among the taints it declares of itself,
whatever that mark's effect and whatever else marks it. Each look of
its node then says `empties`: for each session its node lists
there, in the order of their addresses, its `session` and
`address` with either
`would_carry_to`, the machine a carry would take it to, or `stays`,
why it stays. The node carries none by it, though it be run with
`--eases-carry`: it carries still only to ease itself. What a look
says of it is kept whole in `emptying.json`, in the folder the look's
lines are kept in, as `at`, when it looked, and `empties`, in the
place of what the look before said. The file is its node's
account's alone, of mode 0600 in a folder of mode 0700, so only what
runs as that account or as root writes or reads it, a session its
node starts as itself among them, and a program that can't read it
must not take that as a machine not told to empty. A line kept that
says no
`empties` takes the file away: one of a machine not told to empty,
and the line a node keeps of looks it can't begin. One that says
`empties` and names no session is kept as any, its list empty. So
the file says how the machine stood
at its `at`, which each look kept moves on. One whose `at` is more
than 180 seconds old, three looks at one a minute, or that doesn't
read, says nothing of how the
machine stands now, as where its node stopped; and a machine with no
such file isn't told to empty as its node reads it, or its node isn't
looking, or what it says can't be written there, which its node's log
says. A session is parked this boot where it isn't running, its
presence says `parked`, and that presence names the machine's boot or
either names no boot. One that neither runs nor is so parked
stays, as one that isn't running: no carry takes it, no look
chooses it, and it is named for as long as its node lists it there,
which no carry ends. Where its node lists it with the `state`
`ended`, no holder keeping it parked this boot, and the node's looks
have read it so for ten minutes on end, its row says `ended` too, as
`true`: the machine holds it no more. One look's reading says too
little, since a session may read so for a moment while its holder
begins again. A look that reads it otherwise between begins the ten
minutes again, and so does a node that starts again, which keeps
none of what its looks read; a look counts toward them whether or
not the machine is told to empty. No other row says
`ended`, and none says it as `false`: a row without it is a session
the machine holds, or one the node can't tell that of, as one out of
reach, and a program that doesn't know `ended` counts each row as
held. A session a carry is taking from the machine is
listed there still until the machine it goes to says it, so it is
named until then: by its carry, where that is this node's own, and
else as its node lists it. One this node's own carry has on its way
says no `ended` until that lands, and the ten minutes begin then.
One another's carry has been taking for ten minutes or more may
read `ended` while it crosses, as its node lists it, so a program
that would stop a machine by `ended` first waits out each carry from
that machine that it knows of. A node from before this
may say `ended` at the first look that reads a
session so. So an `empties` that names none says its
node lists no session there; one from a node from before this
says only that none there runs or is parked this
boot. A node looks first only once it has read the sessions it
lists. One from before this may look before that, and
names none then whatever the machine holds, so of such a node a
program that would stop a machine reads none named of two looks
running. It says nothing of a log left on the machine by a session
the node no longer lists there. A line kept
in a day's file for the look's own choice holds `empties` too. A
session stays that is in a turn; is
parked where nothing would wake it, or asleep in a holder's keeping
where whether it is on the person's screen can't be told, as its
holder may have let it wake; holds a lease, is merging a change, has a
heavy run going, or waits on a secret's release or a password prompt;
of which what it is part way through can't be told; whose quest runs
on other machines too, or may, or that names no quest, as a carry is
asked by quest; that says it would refuse, or whose
word of that can't be read; and one a carry of this node's has on its
way, until that lands. One that nothing so keeps stays too while the
carries kept here can't be read, which say what failed and what is on
its way. That the person wrote in it or may see it
keeps none there otherwise. Beside `would_carry_to` the
look says `driven` and `on_screen` as it knows them,
`joined` as the session's holder counts the terminals joined to it,
and `spoken_at`, when its presence says the person last wrote in it,
where that reads as a time no later than the look's; each is `null`
where it can't be told. `driven` and `spoken_at` are the session's
own word, so one whose harness says neither reads `null` under
both, which doesn't say the person never wrote in it: a program
that orders by them takes such a session with the last. In what
order the sessions are carried, and
how fast, is for the program that asks the carries. A session would go
only to a machine with room, by facts fresh enough to place by: a
peer, or a worker the node names that says it takes carries, where a
carried session starts and which isn't itself cordoned; and, where
its node is told `--eases-onto-file`, only to one that file names. It
is placed there as any work is. A machine a session came from within
the hour may be named, and room is as the latest reading says,
whatever the watch holds. Each is placed alone, so two may name a
machine that has room for one. The look leaves out what its node
tells it a carry is refused for, among them a machine the session's
quest was taken back from or was never
given to, a machine beside it that doesn't say an arrival starts a
session, one holding all the sessions it may, and one a carry from
here that failed holds for its half hour, above; and none would go
while its carry is refused whole, as while the person's stop of
agents' starts stands, or while a start its node refused holds every
carry, above. Nothing else the node remembers of its own carries bears
on it: not the day's count, the five minutes after a carry, a
session's pin, or a carry of it refused lately. A carry is judged
again as it is asked, and may be refused then for what the look isn't
told.
Where its node may carry to no machine it hears of, none being one
a carry goes to as said above, the session stays for that, and its
`stays` says that rule and nothing of how full a machine is or how
old its facts are.

The day's carries are counted twice, and the larger counts. One count is
what the node remembers: what it did since it began, and from when it
began, each carry its own lines in `eases` say it made, or would have,
within the day, but one a line says it refused with `kept` false,
and each carry the record of carries keeps `by`
`node@<machine>` and `from` here, a session in both counted once.
A node run with `--eases-carry` writes such a carry, and so does a
made machine's node that carries its session at the asking of a program
on the machine that made it (`CarryAsked`, The Socket), whose line
says `askedBy` beside, or of the cell that started its lane
(`CarryStart`), whose line says `askedByStarter`: each counts here
as the node's own does, and starts the five minutes and pins its
session as one does below. Its own
lines are read from each day's file from yesterday's on, a name
that isn't a day's passed over, and a line it can't read, torn
by a stop part way, counting for none; a line kept after a torn one
starts a line of its own, and a carry is kept however full its day's
file is, but one refused with `kept` false, which is let go as any
other line is once the day's file is full. A
torn line in the record of carries counts for none too,
though it end part way into a letter, and the carry kept after it
starts a line of its own. In either file, a line holding a byte no
letter has counts for none, never as some other session's. While a
day's file, or the folder's list of them, is there but can't be read,
easing doesn't begin, saying why in
its lines, or on its standard error where those can't be written
either. The other count is the record's lines by `node@<machine>`
from here within the day, read at each look. That
record is the person's file to edit, so one cut short lifts no limit,
even across a restart while the node's own lines stand; one that can't
be read stops every carry, saying why. A carry kept by
`node@<machine>`, or said in its own lines, also starts the five minutes
after a carry and pins its session, across a restart; a line that
says its carry was refused with `kept` false holds every ask for
five minutes from its time and its own session's for half an
hour, and no longer. A line dated
ahead counts until a day past its time, which can only hold carries
back.
