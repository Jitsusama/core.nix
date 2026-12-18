## The Socket

Each node serves one unix socket, `<runtime>/mycelium/<realm>.sock`,
reachable only by its account. The runtime folder is
`$AGENTS_RUNTIME_DIR` where that is set, else `$XDG_RUNTIME_DIR`, and on
macOS, which has neither, the account's cache folder
as `getconf DARWIN_USER_CACHE_DIR` names it. The
harness's machine queue keeps its record there too. Off macOS, where
neither is set, it is the temporary folder `$TMPDIR` names, as a
fenced command's does, and a command run so looks for its node there.
Under a `$TMPDIR` every account may write, another account may make
that folder first, so what answers there may be another's: `holds kept`
asks nothing of such an end (A Held Session), and most other
commands still ask whatever answers, which is known. Where `$TMPDIR`
names none either, or a variable says no letters, the login has no
folder and the one left is shared by every account of the machine: a
node serves no socket and ends refused (77), told to set
`$XDG_RUNTIME_DIR` to a folder only its account enters, and a command
looks for no node and ends so too, told to set it to the folder its
node serves in or to name the socket with `--socket`. A command that
names its socket asks that one, and takes the folder that socket lies
in for the one every realm's node serves in: the sessions held and
the other realms' sockets are looked for beside it, and nothing in
the shared folder.

On macOS the runtime folder was the account's temporary folder, `getconf
DARWIN_USER_TEMP_DIR`, until a fenced command's `TMPDIR` hid it. For one
release, while a node, a holder or a pi host started before the move may
still serve there, each side finds the other in either folder. A client
looks for a socket in the temporary folder when the cache folder has
none. A node also links its socket in
there, unless a live node serves there or
it was given `--socket`, so a client started before the move reaches it.
Held sessions stay in the temporary folder for that release, so a node
of now finds what a holder of then holds. None of this applies where
`$XDG_RUNTIME_DIR` names the folder, or `$AGENTS_RUNTIME_DIR` names one
other than the cache folder. The disk guard keeps its status where it
always has: in `$XDG_RUNTIME_DIR`, or on macOS the temporary folder.

It speaks as niri's does: a client writes one request as a JSON line and
reads one reply, `{"Ok": ...}` or `{"Err": "why"}`. A word an ask or an
answer keeps as it was said, as a steer, a line a receptor found and a
hypha's record are, makes it no ask or answer where the word is or holds
an object keyed by `$serde_json::private::RawValue`, the name one
library keeps for a word's own text, or
where its lists and objects lie more than
64 deep one inside another: a record passes such a word on to no reader,
and neither does the socket. A word read only for what it says, as who
asked a start is, is read as the object it looks like where it is one so
keyed, and costs its ask that word alone.

| Request | Reply |
| --- | --- |
| `"Sessions"` | `{"Sessions": [session]}`, this machine's and others' |
| `"Shown"` | `{"Shown": [session]}`, those workers tell of worker machines they link |
| `"Business"` | `{"Business": business}`, what it has on machines it links |
| `"Rests"` | `{"Rests": rests}`, which of those links it would let rest |
| `"HoldsKept"` | `{"HoldsKept": [kept]}`, each session it keeps a line of |
| `"Machine"` | `{"Machine": machine}`, this machine as measured now |
| `"HereMark"` | `{"HereMark": mark}`, the person at its maker or away |
| `"Machines"` | `{"Machines": [machine]}`, this machine first, then each other |
| `"Builders"` | `{"Builders": [builder]}`, the builders it sends Nix builds to |
| `{"StartedBy": [held]}` | `{"StartedBy": {held: address}}`, the starter its book names for each held id here, or else the cell that book's line keeps as asking a start relayed here, as a held session's `started_by` says, the rest left out |
| `{"StartedOn": [address]}` | `{"StartedOn": {address: [{"machine", "held"}]}}`, the holds on other machines that its book of starts names each address as the starter of. An ask names 1024 addresses at most, each of 1 to 255 letters and digits, and one that doesn't is refused whole. The holds are newest first and 64 an address at most, each only while exactly one session the node lists names that hold; an address it says none for is left out |
| `{"Returns": [session]}` | `{"Returns": {session: {"held_before", "returning", "rehearsal"}}}`, what its row says of each session of this machine named, 1024 at most: the holds it stood in before, left out where it says none, its return after a boot without `said`, `begins` and `cause`, left out where it says none, and `rehearsal`, `true` where its row says it is a rehearsal and left out where not; a session whose row says none of the three, or it holds no row of, is left out |
| `{"Stands": [session]}` | `{"Stands": {session: stands}}`, how each session named stands on this machine, 256 at most: `runs`, `parked`, `carried`, `ended` or `unknown` (the `end` kind, below) |
| `{"StandsOn": {"machine", "sessions"}}` | `{"Stands": {session: stands}}`, how each session named stands on `machine`, 256 at most, as the machine a link here reaches under that name answers once, no link dialled for it, or of this machine as above; refused in words that open with the machine's name (the `end` kind, below) |
| `{"UsesOn": {"machine", "sessions"}}` | `{"Uses": {session: uses}}`, what each session named uses on `machine`, 256 at most, as the machine a link here reaches under that name answers once, no link dialled for it, or of this machine from its own holds; a session its machine says no `uses` of is left out, and it is refused in words that open with the machine's name (the daemon interface, below) |
| `{"JoinBack": {"machine", "held", "token", "from"?}}` | `{"JoiningBack": {"from"}}`: a stream is being started from the machine `from` to the window that waits by `token`, for the session held as `held` on `machine`. A window says the first three and its node asks `machine` over the link that machine dialled; the end of a link this node dialled says `from` too, the machine the window waits on, and this node starts the stream itself (the daemon interface, below) |
| `{"SessionsOn": {"machine"}}` | `{"SessionsOn": [session]}`, each of `machine`'s own sessions as its own node says them, 512 at most: who it is, how it stands, kinds and instants, none of its words, as the machine a link here reaches under that name answers once, no link dialled for it, or of this machine itself; `{"SessionsOn": "older"}` where a build on the way to that machine is from before this ask, so it was asked nothing; refused in words that open with the machine's name (the `end` kind, below) |
| `{"Fared": {"machine", "lines": [[id, fare]], "made", "stuck"?}}` | `"Noted"`: how lines fared on its link with `machine`, in a word made at `made`, said by an end that runs apart from the node, and refused from a process that doesn't hold that machine's claim, or on a Mac isn't judged the person's. `stuck` is what that end heard `machine` say each of its sessions is stuck on, `{session: word}`, all of them in each word: `{}` says none is, a word without the key says nothing of them, and one past a bound is read as without it, the lines noted all the same (A Link) |
| `"Offers"` | `{"Offers": {"offers", "unanswered"}}`, asked of each provider now |
| `{"Place": work}` | `{"Placement": placement}`, where the work goes |
| `{"PlaceToStart": work}` | `{"Placement": placement}`, as `"Place"` for a start, counted here as one |
| `{"Start": {"work", "folder", "strict", "command", "may_cost", "once", "title", "owner", "made_by"}}` | `{"Started": {"machine", "held", "folder", "attach", "launched"?, "tree"?, "no_starter"?, "fence"?}}` |
| `{"Takes": {"starts", "ordered", "proven", "told"}}` | `{"Placement": placement}`, the last start's, placed as `"Start"` would, or a refusal; starts nothing |
| `{"Sprout": {"words", "folder", "from", "asker", "on", "cwd", "needs", "tolerates", "model", "typed", "behind", "quest", "give", "unattended", "rehearsal", "once", "surface", "typed_here", "screen", "quest_as", "fence", "persons_model", "kind", "stays"}}` | `{"Started": {"machine", "held", "folder", "attach", "address"?, "launched"?, "tree"?}}`, as for `"Start"` and with the address its session is present as, or `{"Refused": {"code", "why"}}` |
| `{"Places": {}}` | `{"Places": [{"folder", "name", "kind", "out", "checkOut", "origin"}]}`, where work can begin, as the asker sees the disk |
| `{"Keeps": {}}` | `{"Keeps": {"steers", "waiting", "parked", "held", "mesh", "state", "shares", "holds", "copies", "copies_in", "relays"}}`, the folders the node was started with, the names it is told the machine that keeps copies says, and whether it relays |
| `{"Guarded": {}}` | `{"Guarded": [network]}`, the networks the node was started to guard, in the order given, an empty list where it was given none |
| `{"TakenUp": {}}` | `{"TakenUp": {"made", "quests": {ID: {"began_on", "taken_up", "last_write", "named_by"}}}}`, the hyphae the node took up from the workers that began them, an empty `"quests"` where it shares none |
| `{"ReadsAsHere": {"machine", "held", "session"}}` | `{"ReadsAsHere": "Yes"}` or `{"ReadsAsHere": {"No": why}}`, whether a session in that hold on that machine, or that session where no `held` is said, reads a quest here as it would here, by this node's book of starts alone ([A Hold That Reads as Here](the-socket/hyphae.md#a-hold-that-reads-as-here)) |
| `{"Hypha": {"quest", "document", "asked_by"}}` | `{"Hypha": {"record", "document"}}`, a quest this node's store holds: its record, and one document of it where one is named, whole or kept and why ([Hyphae](the-socket/hyphae.md#hyphae)); `asked_by`, `{"machine", "by"}`, is who asked as the end of a link says, for the log alone, and absent where a client asks for itself |
| `{"HyphaPiece": {"quest", "document", "begins", "hash", "asked_by"}}` | `{"Hypha": {"record", "document"}}`, one piece of a document too long for one answer: the piece that begins `begins` bytes into its text, with the `hash` its first piece gave where this asks a later one ([A Long Document, a Piece an Ask](the-socket/hyphae.md#a-long-document-a-piece-an-ask)); `asked_by` as `Hypha` has it |
| `{"Chemosense": {"words", "most", "of_realm"?}}` | `{"Chemosense": {"machines": [{"machine", "said"}]}}`, which of this node's quests say the words, of its own machine's records, and of each machine its links reach for a session in a hold where the node hangs from none; only of the quests that name its realm where `of_realm` says so: at most `most` rows a machine, one a quest, each with a document's name and a passage, and refused whole past a bound ([Chemosense](the-socket/chemosense.md#chemosense)) |
| `{"RoomSenses": {"room", "source", "units", "after", "ask", "opened", "fences"?}}` | `{"RoomSensed": {"lines", "count", "shut"}}`, what a worker machine this node made is told of the units it senses, as the end of its link asks (frame 24): each unit beneath those asked that moved after `after`, lowest count first, named in any list of the table where `fences` says its cell runs in `"fence"` or `"none"`, open to every cell where it says `"strict"` or nothing; answered only to the node's own process and for a machine a link it keeps in that process reaches; one that would tell nothing is held until something it asks of moves, an hour at most, or its asker hangs up |
| `{"Recall": {"from", "asked", "proven", "made"}}` | `{"Recalled": {"recalled", "unread", "unread_why"}}`, what this machine's reader found of a recall the machine that made this one asked, as the end of its link says (A `recall` searches what sessions wrote); every other asker is refused |
| `{"Entries": {"session", "after", "follow", "last", "before", "lean"}}` | `{"Entering": {"machine"}}`, then an `Entered` a line: what a reader says of the log a session writes, or of a page of it, this machine's for a session here and, over a link this node dialled, the reader of the machine that runs it, which `machine` names (A session's entries are said as data); the person's own login is answered any session's; an asker the node proves is a session is answered those of any session this node keeps where it runs looser than strictly fenced, and where it is strictly fenced those of a session it started, judged as `EntriesAs` is; of a session on another machine it is judged by that machine's node, which is told the session that asks and whether this node judged it looser than strictly fenced; any other is refused |
| `{"EntriesFor": {"from", "asked", "proven", "made"}}` | `{"Entering": {"machine"}}`, then an `Entered` a line, as `Entries` is answered: what this machine's reader says of the log a session here writes, asked by this machine's end of a link for the machine at its other end; only the machine this one reads as its maker is answered |
| `{"EntriesAs": {"from", "asker", "asked", "proven", "made", "looser"}}` | `Entering` and then `Entered` lines to the last, or an `Err`: what `EntriesFor` asks, asked by this machine's end of a link for the session `asker` on the machine at its other end, an ask of its own so that none is answered as the person's; one said `looser`, that machine's node's word that the session runs looser than strictly fenced, is read a session this node keeps, on a quest or on none, but one whose quest names another realm or keeps its documents home, where a link's end says the link's key proved that machine, and any other is read only for the session this node's book of starts says asked the start of the hold the one asked for began in, by the node's own record, and every other refused, naming whose quest to ask (The Daemon Interface) |
| `{"GlimpseFor": {"from", "asker", "asked", "proven"}}` | `{"Glimpsed": {"lines", "ended"}}`, or an `Err`: what a daemon this node was given serves, read for five seconds, asked by this machine's end of a link for the session `asker` on the machine at its other end; answered only where `proven` says a key proved that machine, and no node answers it yet (Glimpses) |
| `{"Fork": {"session", "words"}}` | `{"Forked": {"session", "address", "from", "started"}}`, the new session, once present, and its start as `"Started"` says it |
| `{"Regrow": {"session"}}` | `{"Regrew": {"session", "address", "started", "ended"?, "took_ms"}}`, the same session under a new hold, once present: its start as `"Started"` says it, the hold ended for it where one was, and the milliseconds from the ask to its presence |
| `{"RegrowFor": {"from", "session", "by", "asker"?}}` | `"Regrew"` as a `"Regrow"` answers it, of a session here that the node of the machine `from` asks regrown, to the end of its link with `from` alone, or an `Err` saying why none was (below) |
| `{"BulkSend": {"quest", "session", "to", "pass"?}}` | `{"BulkFared": {"parts": [{"file", "bytes", "sent", "landed"?, "refused"?}]}}`, a send taken: the parts of a carried session's scratch this node then sends the machine `to` by a stream of their own, each as its done file names it and `sent` 0, only where the carry is marked as going there ([A Send Asked of a Node](the-bulk-road.md#a-send-asked-of-a-node)); with `pass`, from 1 to 9999, the parts of that pass ahead of any carry, as the session's ahead file names them, only where the mark beside that file binds it to `to` ([A Pass Ahead](the-bulk-road.md#a-pass-ahead)) |
| `{"BulkFared": {"quest", "session", "to", "pass"?}}` | `{"BulkFared": {"parts"}}` as `BulkSend` answers it, each part as it fares now: the bytes the machine sent to holds of it, the sum it hashed once the part `landed`, or the words it was `refused` in; an `Err` where this run of the node took no such send |
| `{"BulkLanded": {"quest", "session", "from"}}` | `"Noted"` where this node, reading for itself that every part the done file it holds from `from` names of `session`'s scratch lies whole, asks that session's lay as a laid run on its own machine; an `Err` where it reads otherwise. The landing end of a bulk stream says it as a last part lands ([A Landing Told to Its Node](the-bulk-road.md#a-landing-told-to-its-node)) |
| `{"Steer": {"address", "steer", "proven", "surface"}}` | `{"Steered": {"machine", "by", "carries_on", "carries_with", "surface"}}`, where it was put, or judged where a wake or a park written nowhere leaves no line, who ordered a carry, whether the node carries it on, whether with those it named, and the surface the node laid on its line |
| `{"Orchestrates": {"heads", "quests"}}` | `"Orchestrated"`, to whoever asks, nothing kept: answered for a harness from before this (A Node Tells a Session to Carry Itself) |
| `"Orchestrating"` | `{"Orchestrating": {}}`, to whoever asks, as of a session that orchestrates none |
| `{"Free": {"quest"}}` | `"Orchestrated"`, to whoever asks, nothing freed |
| `{"Starts": {"act"}}` | `{"Starts": {"stopped", "newest", "rooms"?}}`, `stop`, `resume` or `list` from the person's own login |
| `{"Bid": {"change", "mode", "by", "surface", "showing"}}`, `showing` left out where the press names none | `{"Bidding": {"change", "person", "mode", "by", "surface", "at", "showing"}}`, what the person bids of a post in their name on `change`, as the node keeps it, asked by a surface it proves ([Biddings](the-socket/biddings.md#biddings)) |
| `{"Bidden": {"from", "bidding"}}` | `{"Bidding": {"change", "person", "mode", "by", "surface", "at"}}`, the bidding the node then holds for that change and person, asked by a link's end in the node's own process of one the machine at its other end told it ([Biddings](the-socket/biddings.md#biddings)) |
| `{"Arrange": {"host", "author", "repository", "paths", "mode", "state", "by", "surface"}}` | `{"Arrangement": {"person", "host", "author", "repository", "paths", "mode", "state", "by", "surface", "at"}}`, what the person arranges with `author` for `repository` on `host`, as the node keeps it, asked by a surface it proves ([Arrangements](the-socket/arrangements.md#arrangements)) |
| `{"Arranged": {"from", "arrangement"}}` | `{"Arrangement": {"person", "host", "author", "repository", "paths", "mode", "state", "by", "surface", "at", "from"}}`, the arrangement the node then holds for that author and repository, `from` only on one a link brought, asked by a link's end in the node's own process of one the machine at its other end told it ([Arrangements](the-socket/arrangements.md#arrangements)); where `arrangement` holds the one key `bearing` it is the realm's bearing, answered `{"Bearing": {"text", "sha256", "at", "from"}}`, the bearing the node then holds ([A Realm's Bearing](the-socket/a-realms-bearing.md#a-realms-bearing)) |
| `{"LayBearing": {"text"}}` | `{"Bearing": {"text", "sha256", "at"}}`, the realm's bearing as the node keeps it, the person's standing words to every session of the realm, laid whole at a node no machine made by the person's own login or an agent shown unfenced ([A Realm's Bearing](the-socket/a-realms-bearing.md#a-realms-bearing)) |
| `{"LowerFence": {"session", "why"}}` | `{"FenceLowered": {"session", "lowered"?}}`, a session seen in the agent fence by mistake returned to none, while it stands nowhere here, by the person's own login or an agent shown unfenced, with `lowered` the lowering as the node keeps it, `{"was", "at", "by", "asker"?, "asker_session"?, "why"}`, left out of a session it never saw in a fence ([A Fence Lowered](the-socket/a-fence-lowered.md#a-fence-lowered)) |
| `{"StartsOf": {"machine", "act", "from"?}}` | `{"StartsOf": {"machine", "ended"}}`, how stopping, resuming or listing the starts agents ask of `machine`'s node ended: `ended` is `{"stopped": {"newest"}}` or `{"allowed": {"newest"}}`, how they stand there after it, or one of `unreached`, `unknown`, `refused`, `unasked`, `not-its-maker` and `too-old` as `{WORD: {"why"}}` (below) |
| `{"Rooms": {"act", "machine"}}` | `{"Rooms": {"rooms"}}`, after `add` or `remove` names `machine` a room or takes it out, or `list`, as the rooms below say |
| `{"AgentMachines": {"act", "machine"}}` | `{"AgentMachines": {"machines"}}`, the request above by the word it is to have: judged the same, and answered in the word it was asked in, so a node takes both and a command says this one only once no node runs that knows `Rooms` alone |
| `{"MadeSaid": {"place", "said", "by"}}` | `{"MadeSaid": {"kept", "words"}}`, what the program that made a machine did to it, `stopped`, `started` or `released`, said once at the node's own socket between its dials: whether the node kept the word and one line of why, as a maker's word below says |
| `{"Update": {"machine"}}` | `{"Updated": ending}`, as its updater said it |
| `{"Stood": {"machine"}}` | `{"Stood": stood}`, how the take of the build `machine` runs went, as its own node says it (below) |
| `{"DialTurn": {"machine", "within"?}}` | `{"DialTurn": turn}`, below |
| `{"Stays": {"machine", "lift"?, "from"?}}` | `{"Stays": {"machine", "stands"?}}`, what stands as the mark that keeps `machine` on its build once it was laid or lifted, in the mark's own words, and no `stands` where none does |
| `{"Stops": {"machine", "act", "from"?}}` | `{"Stops": {"machine", "ended"}}`, how keeping the record of a stop in `machine`'s stops folder, or dropping one from it, ended: `ended` is `"kept"`, `"dropped"`, `"no-folder"`, or one of `unreached`, `unknown`, `refused`, `not-its-maker` and `too-old` as `{WORD: {"why"}}` (below) |
| `{"CarryAsked": {"quest", "to", "from", "unit", "why", "stands"?, "withdrawn"?}}` | `{"Carried": {"step", "state", "machine", "sessions", "handed", "standsUntil"?}}`, `step` `handed`, once every session of `quest` here is told the carry to `to` that the unit `unit` on `from`, the machine that made this one, asks, and this node carries them on together, `handed` each address, and `standsUntil` the time its order stands until where `stands` said for how long; or refused with no session told (below). Said with `withdrawn`, `step` `withdrawn` once each session of `quest` running here is told the order is taken back, `sessions` each address told |
| `{"CarryStart": {"quest", "to", "from", "unit", "why", "starter"}}` | `{"Carried": {"step", "state", "machine", "sessions", "handed"}}`, `step` `handed`, once every session of `quest` here is told the carry to `to` that the cell `starter` names asks from the hold `unit` on `from` as the starter of their lane, and this node carries them on together, `handed` each address; or refused with no session told (below) |
| `{"Secret": {"session", "want", "given", "argv", "minutes", "value", "from"?}}` | an `Err`: a node of this build has no place to run a secret's command, so a value the end of its link with the machine that made it hands it is refused so, and any other asker's as no such end's (below) |
| `{"Unbegun": {"session", "held"?, "from"?}}` | `"Noted"` where the arrival of `session` that a carry of the machine `from` asked of this one began no session here, to the end of its link with `from` alone, or an `Err` saying why that can't be said (below) |
| `{"Settle": {"machine", "tree"?}}` | `{"Settled": {"trees", "scratch"?, "let"}}`, what became of the trees a carry left on `machine`, which the session asking was carried from, or of the one `tree`, as that machine's node said it: this node asks that machine for the session it proves asks and for no other, or an `Err` saying why none was let go ([A Session Asks the Machine It Left to Settle](carrying-a-quest.md#a-session-asks-the-machine-it-left-to-settle)) |
| `{"SettleAsked": {"session", "tree"?, "from"?}}` | `{"Settled": {"trees", "scratch"?, "let"}}`, what became of each tree the carry of `session` left on this machine, or of the one `tree`, settled now, to the end of its link with `from` alone and only where this node sees `session` running on `from`, or an `Err` saying why none is let go (the same section) |
| `{"SettleLanded": {"session", "arrival", "from"}}` | `{"Settled": {"trees", "scratch_left"?, "let"}}`, what became of each entry right in the scratch the carry of `session` left on this machine, taken by `pi-carry settle --landed` on `arrival`, the session's arrival file as `from`, the machine it landed on, wrote it, an object of 262144 bytes at the most; to the end of its link with `from` alone, only where this node's own record says that carry left for `from`, it sees `session` running there and it sees no session of that carry's hypha running here, or an `Err` saying why nothing is taken. One that says any other key is no request. No session and no client asks it: a node asks it by itself ([A Node Asks the Machine a Session Left to Take Its Scratch](carrying-a-quest.md#a-node-asks-the-machine-a-session-left-to-take-its-scratch)) |
| `{"LayAhead": {"quest", "session", "to", "drop"?}}` | `{"LaidAhead": {"pass"?, "no_scratch"?, "whole_next"?, "dropped"?, "files"?, "bytes"?, "why"?, "trees"?}}`, what came of the pass ahead of `session`'s scratch of the hypha `quest` asked laid on the machine `to`, where that session will land, or with `drop` of that pass asked dropped, as that machine's node said it: `pass` the pass that stands laid whole, or with `no_scratch` a pass with no scratch, which names trees and holds nothing of it, or `why` none was, and `trees` what cutting that session's trees ahead came to there. This node asks only for a session that stands here, for the person, its own programs or that session itself, and waits with no bound of its own: the run's end there ends the wait, or the link's, said as an `Err` once no link holds for it, as is why nothing was asked ([A Node Asks the Landing Machine to Lay a Pass Ahead](carrying-a-quest.md#a-node-asks-the-landing-machine-to-lay-a-pass-ahead)) |
| `{"LayAheadAsked": {"quest", "session", "fence", "drop"?, "from"?}}` | `{"LaidAhead": {"pass"?, "no_scratch"?, "whole_next"?, "dropped"?, "files"?, "bytes"?, "why"?, "trees"?}}`, what came of `pi-carry ahead` run here for `session`, as a session's account in `fence` or a stricter one, to the end of its link with `from` alone and only where `session` neither stands here nor has a start in hand and `quest` is shared here with `from`, or an `Err` saying why nothing ran (the same section) |
| `{"MovesFor": {"hours", "from"?}}` | `{"Moves": {"by", "line"?, "moves", "left_out"?}}`, the moves this machine holds a line of over the last `hours`, 1 to 336, in the lines `mycelium timings --moves` prints, the newest 256 at most, read as it is asked, to the end of its link with `from` alone and only where this node's book says it made `from`, or an `Err` saying why none is said ([A Worker Machine Asks for the Hour's Moves](carrying-a-quest.md#a-worker-machine-asks-for-the-hours-moves)) |
| `{"RelayedEnded": {"from"?}}` | `{"RelayedEnded": {"ended", "cut"?, "unsettled", "at"?}}`, how the holds that starts relayed from the machine `from` began on this one ended, by this node's book of starts, to the end of its link with `from` alone, or an `Err` saying why that can't be said (below) |
| `{"EndedFrom": {"from", "ended"}}` | `"Noted"` where this node's book keeps each end the node of the machine `from` said of its own holds, on the start this node counted, from the end of its link with `from` alone, or an `Err` saying why not (below) |
| `{"Take": {"machine", "kind", "path", "from"?, "passed"?, "vouched"?, "to"?, "onward"?, "to_all"?}}` | `{"Taken": taken}`, how `machine` took the signed build at `path`, as its `taken` fact says it |
| `{"End": {"held", "tree"?}}` | `{"Ended": {"machine", "held", "ending"}}`, `ending` `gently` or `killed`; `tree`, `handed_back`, `pushed`, `clean` or `drop`, is read, and nothing is judged or kept by it (A Held Session) |
| `{"EndStart": {"held", "from", "cell"}}` | as `End`, from a link proved to be machine `from`, ending for its starter `cell` a start relayed from there, or the hold that start's session stands in since, or a hold a carry's arrival began whose line says its session left started by `cell`, heard standing on `from` (A Held Session) |
| `{"EndOrphan": {"held", "from", "orphaned"}}` | an `Err`: a node ends nothing for the orchestrator of a starter that has ended, whom `orphaned` names, and reads the ask as an ask of its own, so that a client from before this is refused in words (A Held Session) |
| `{"Run": {"work", "folder", "command", "by", "from", "asked_by", "quest", "proven", "made", "made_alike", "act"?, "fed"?, "asked_on"?, "commit"?, "stranger"?, "laid"?, "laid_stranger"?, "ran"?, "cores"?}}` | `{"Running": {"machine"}}`, then a `Ran` a line |
| `{"Act": {"name", "on", "with"?, "fed"?}}` | as `Run`, `{"Running": {"machine"}}`, then a `Ran` a line: the act machine `on` declares by `name`, run there by the name alone, or `with` the one word its row says it takes, and `fed` the bytes of input that follow as a fed run's do where its row says it is fed; any other word is refused as no request |
| `{"Lend": {"budget", "method", "path", "headers", "body"}}` | a `Lent` a line, no reply first (Borrowing a Lend) |
| `{"LendBeside": {"from", "lend"}}` | a `Lent` a line, no reply first, lent of what this machine was handed to `from`, a worker machine beside it a link proved, asked by that link's end alone (A Worker Machine Lends One Beside It) |
| `{"Hands": {"from", "hands"}}` | `"Handed"`, from a link the node keeps to the machine this one borrows from, asked by the node's own process alone, taking its lend as this machine's own (Borrowing a Lend) |
| `{"Messages": {"groups", "limit"}}` | `{"Messages": [message]}`, oldest first |
| `{"Send": {"from", "groups", "intent", "text", "re", "proposes"?}}` | `{"Sent": message}`, carrying `"proposes": true` where it was kept as a proposal; `proposes` with a missing or empty `re`, or with another realm's `realm`, is refused |
| `{"Send": {"from", "groups", "intent", "text", "re", "realm"}}` | `{"Sent": message}`, or refused |
| `{"Send": {"from", "groups", "intent", "text", "re", "program"}}` | `{"Sent": message}`, said under the node's own name for a program that is no session, or refused (below) |
| `"Flows"` | `{"Flows": {"to"}}`, the realms a `Send` may name |
| `{"Cross": {"message", "from_realm"}}` | `{"Sent": message}`, or refused |
| `{"Watch": {"groups", "recent", "messages_only"?}}` | `"Watching"`, then events; no `groups`, no messages; `messages_only`, no sessions |
| `{"Sense": {"senses", "after"}}` | `"Sensing"`, then `{"seq", "told"}`: how each unit beneath `senses` stands, then a line as one moves, of this node's own `cells` and `machines` alone (Cells and Machines Are Sensed Too) |
| `{"Senseable": {"address"?}}` | `{"Senseable": {"fence", "sources"}}`, what may be sensed on this machine: each source by name with its `units`, `fields`, `about`, `means` and, as `open`, the units of the table open to the asker: every unit to the person's own login; those open to its fence to a session proved to be the one at `address`; and to any other asker those open to every session. It is refused to nobody (Sensing) |
| `"Present"` | `"Present"`, then held open while its process runs |
| `{"Joined": {"on", "held"?, "host"?, "conversation"?, "window"}}` | `"Joined"`, then held open while the join runs, from the person's own login |
| `{"Spawned": {"pid", "started", "session"}}` | `"Spawned"`, from a pi host, of its own spawner (A Hosted Session's Spawner) |
| `{"Tends": {"session"}}` | `"Tends"`, then held open while the tender runs, from a program in the hold that tends the session (A Session's Tender) |
| `{"Typed": {"session", "sha", "at"}}` | `"Typed"`, from the pi that owns `session`, of a line its own terminal gave it, on a connection of its own (The Person's Marks) |
| `{"WasTyped": {"sha", "session"?}}` | `{"WasTyped": {"at", "session", "machine", "joined", "fenced"}}`, or `{"WasTyped": null}` where the node holds no such mark (The Person's Marks) |
| `{"WasSteered": {"address", "name", "sha"}}` | `{"WasSteered": {"surface", "at", "typed"}}` once, to the pi that goes by `address`, then `{"WasSteered": null}` (The Person's Marks) |
| `{"WasStarted": {"session", "sha"}}` | `{"WasStarted": {"surface", "at", "typed"}}` once, to the pi that owns `session`, of the first words its start handed it, then `{"WasStarted": null}` (The Person's Marks) |
| `{"SteerCrossed": {"from", "address", "name", "sha", "typed"}}` | `"SteerCrossed"`, from the end of the node's link with the machine that made it (The Person's Marks) |
| `{"SteerPassed": {"from", "address", "steer", "on", "checked", "dialled", "surface"?}}` | `{"Steered": {"machine"}}` once the machine `on` has the pick, or the clearing, from the end of the node's link with `from`, where the node vouches it (The Person's Marks) |
| `{"Keyed": {"address", "machine"}}` | `{"Keyed": {"again_s"}}`, from the program the machine declares as `proves_keys`, of a cell the node lists (The Person's Marks) |
| `{"Carry": {"machine", <word>...}}` | `"Carrying"`, then what it asks of `machine`, or an `Err` for a process not taken as the end of its link with `machine` |
| `"Health"` | `{"Health": health}`, then another each time it moves |
| `{"Turn": {"session"}}` | `"Turn"`, once a holder may resume `session` (A Held Session) |
| `{"TurnTold": {"session"}}` | `"Waits"` each second while the turn waits, then `"Turn"` |

A `Send` naming another realm, and a `Cross`, may be refused by a flow,
answered `{"Refused": {"code", "why"}}` beside `Ok` and `Err`: `why` is
one line for the sender, and `code` one of `no_flow` (no flow that way),
`not_text` (not a `fyi`, `finding` or `question` to peers by address),
`unheard` (no session of the other realm goes by an address it names)
and `unreached` (the other realm's node here doesn't answer). A message
sent across carries `fromRealm`, and one left waiting for a link to
carry it `forRealm`. A `Send` naming its own realm is a plain send.
A message answering a hold (`re`) on the person's word that it is over
carries `endsHold`, kept as its sender's file says it, and nowhere else.
A message carries the `pid` that wrote its file, `hosted` when its
sender is a conversation in a shared host, and the group it `invite`s
those it names to, each as its file says it and none where the file
says none or something it can't read, so a session reading the mesh
through a watch knows its own messages come back and joins what it is
invited to, as one reading the folder does. The `pid` is a process on
the machine whose file it is: a node's own `Send`, and a message taken
from another realm, carry the node's, and say neither `hosted` nor
`invite`; one a worker's session sent through the worker socket
carries the process the kernel names for its connection ([The Worker
Socket](the-socket/the-worker-socket.md#the-worker-socket));
one a link carried from another machine
carries a process there. So a session knows its own by `pid` only
beside its `from`, and
only for what it wrote itself. `invite` is the mesh target as written
(`#harness`), not a group's name (`harness`). Every other field its
file says, as a hold's `starts` and `ends`, a watch says as the file
does, beside these, so a field a sender adds reaches those reading
through a node built before it. None of them crosses into another
realm, and a link carries a message's file whole, as it always has,
but for the keys only a node writes.

A message that carries `from_proved`, which is `true` or left out,
is one whose node proved the asking process to be the session `from`
names. The node writes the key as the line is sent and at no other
time. At this socket it proves who asks a `Send` as it proves the
asker of an act: the one session whose own process the asker is or
runs below, or whose pi host said the spawner it runs below, which
must stand on this machine and answer to the line's `from`. Where
several sessions share one pi host, the session is the one that
host names for the asker's forebear, which holds against habit and
mistake and not against a session set on naming another of its
host. At a worker socket the line is its session's by the
connection that holds the session's presence, or by the hold the
kernel puts the asker in where one session alone presents there
(The Worker Socket). A `Send`
nobody is proved to ask goes as any `Send` does and only lacks the
key: a program saying a line under a session's name, a line said
from a process several sessions share, and every `Send` at this
socket where sessions run as an account of their own, since none of
them reaches it. A node from before the key leaves it out, so its
lines read as lines nobody proved.

The key is a node's word and never a file's. A session's harness may
write a message into the mesh's folder itself, key and all. So a
node keeps in its memory alone, for the newest 4,096 lines, which
it marked at a send and which a link of its own took marked from
the node at its other end, where this machine held no line of that
id. Each is kept by the id its file is read by, whatever id the
file says, and in the words the node kept it in: every key of
it but those a machine writes on its way, which are this key,
where a link heard the line and that one filed it. The
node says the key in an answer, on a watch and over a link only
for those, in those words. Any other line that carries the key is
handed on without it, and so is every line marked before the node
last started. A link takes the key only from an end that says
`proves_from` as it connects (A Link) and strikes it from every
other end's lines, since a node from before the key sends a file
whole. So a key read through a node, here or on any machine a
link reaches, was written by the node of the machine the line was
sent on. A reader of the folder's own files reads what the file
says, which proves nothing where sessions write that folder.

A `Send` on a machine that declares itself a worker is judged by the
name it is said under, since another machine takes a worker's line
only from a session it holds a presence for. One said under a name
only another machine's session answers to, as the presences held here
say, or under a name no session holds by a process the kernel puts in
no hold here, goes no further than this machine. Where no session
standing here hears it (none answers to an address it names, or lists
a group it names or one within it), it is answered `Err` in one line
that opens with the machine's name, and nothing is kept. Where one
does, the message is kept carrying `no_further`, `held-elsewhere` for
the first and `held-nowhere` for the second, and no link says it to
another machine. A message to the machine-wide group, one said while
the reading of presences came up short, and one said on a worker that
made a machine still standing are not judged so, and go as before.

A `Send` carrying `program` is a line a program of this machine says
that is no session, and so has no name another machine takes a line
under. `program` is that program's label, 1 to 32 of `a` to `z`, `0`
to `9` and `-`, and the `from` beside it is empty: the node writes
the message under its own name, `mycelium@<machine>` with each `-` of
the machine's name an `_`, and keeps the label as the message's
`program`, a key only a node writes. So a reader tells a program's
line by a node's name and that key together, and which program by the
label alone. The node holds the line as its own, as it does what it
says of itself, and it goes wherever a node's own line goes; it is
not judged as a worker's `Send` above is. It is said at this socket
only for a process the kernel names, of the node's own account, that
runs in no hold kept here, since a session says under its own name,
and under no label the machine's declaration names in a row of its
`programs` (below), which only that row's account says under, at
the worker socket (The Worker Socket). Any other
asker is answered `Err` in one line that ends with what to say in its
place, and so is a label that is none, refused whole and never cut, a
`from` that names a sender and a `realm` other than the node's; none
of them keeps anything. A node's name is no peer's address, so an
answer by address to a program's line reaches nobody, and its sayer
is told so: a line to that name names no group, and is refused as it
is said. An answer that names the line in `re` is carried to the
machine whose node said it (A Link), whatever peer or group it is
sent to, and is read there by a watch of the label, which the worker
socket keeps for the account the declaration gives that label. A
`Send` with no `program` is written and read as it was before the
key.

A message may say what it `bears`: words that are none of its
sender's own to send as it likes, marked by its session's harness
on its own road for them and never from what a model wrote. One
word is known, `"bears": "typed-line"`, a line the person typed
that is sent on as a need. A node from before this word reads
nothing under it, and drops it from a message said at its worker
socket, so a typed line crosses such a node unjudged. Where it
is read, the message leaves the machine its session runs on only
once that machine's node has asked of it the one judge of what
leaves a machine (The Daemon Interface, `EntriesAs`), by the
road `typed-line`: every session of the machine that answers to the
message's `from` is on a quest whose README names the node's realm
and whose documents the node sends, or says in its presence that
the person chose its realm (Carrying a Quest). `from` is what the
message was signed with, and no proof of who laid its file. The
harness lays
the file where a link reads it, so the node keeps its answer for
its links, in memory alone, and a link sends the message only once
it is marked to leave: one not judged yet waits, as does one marked
to stay, of which a link notes nothing, so it goes should a later
node mark it to leave, and one a node
that stopped had judged is judged again as the next reads it, among
the newest messages it reads as it starts. It keeps its answer of
4,096 messages at most and lets the oldest go first, saying so once
in its log as the first goes; a line whose answer is gone stays, as
one not judged yet, until the node judges it again. The end of a
link another machine dialled runs apart from its node and reads
none of that memory, so on a machine nothing made it keeps the
node's answers by a watch of the kind `leaves` (The Daemon
Interface), asked on the connection it already watches that node
by: it holds no answer until the watch's first, lets each go as the
watch ends, and under a node from before the kind holds none, so a
line that waits on the judge stays there, which the end's log says
once. A message under a name
only another machine's session holds is passed on unasked, since a
machine nothing made marks nothing it hears from another and so
can't tell such a line by any other sign; one under a name no
session holds stays; one a link kept as heard from another machine
is asked of nothing; and on a machine made to work nothing is
asked, as of a carry (Carrying a Quest), and a link's end there,
which holds the node's own test of that (it declares a worker and
its record names its maker), sends such a line with no answer
read. Any other value under
`bears` stays where it was laid, whoever said it, and is refused
to a worker's session as it is said (The Worker Socket). The
sender of a message that stays is told so by the node, in one
finding that answers it, once a day for each reason: `MACHINE
sends your line ID to no other machine: its node finds your
session on no hypha its realm shares, so nothing shows its words
may leave: say it to a cell here instead`, the one line whatever
the judge's reason, 234 characters at a machine's name of 34 and
an id of 36; or, of a word unknown, `…: it bears a word this
node's build doesn't know: say it again once this machine's node
is of a later build`. Each cell on its own machine hears the
message as ever, and the node tells no sender that such a line
reached nobody. A flow carries no `bears` into another realm. A
program's line bears nothing: the `Send` that says one carries no
`bears`, a worker's message that names a `program` is refused
before what it bears is read, and a message laid under a node's
name that says `bears` all the same is under a name no session
holds, so it stays.

`Business` answers what the node has on each machine whose claim its
own process holds now, as `{"says", "weighs", "linked"}`. A link holds
its machine's claim while it runs, so these are the machines the node
links itself, never one whose link another machine dialled; what puts
a machine away as its link ends holds the claim for that moment too,
so a row is no proof a link stands. `linked` names each by `machine`,
in the order of their names, with what the node has there: `sessions`,
how many it holds under that machine that haven't ended, one out of
reach among them; `parked`, how many it holds there that read as ended
and stand still, as a parked one does for its address; and `lasting`
where the machine is no worker of the node's. Each is left out where
there is none. `weighs` names what the node weighed, by those names: a
machine with none of them is unknown in all else, since a quest shared
with it, a lend, a start or a carry on its way there, a line waiting
for it and the sessions it tells of worker machines beside it are not
weighed yet. A row is said once its link holds the claim, before that
machine's sessions are heard, so one read just after the node started
may say none where some are. `says` is the whole in one line. Nothing
is ended, rested or dialled by this: it is read first, so the number
is known where it matters. The reply is made apart from the node's one
thread. `mycelium business` prints it, and fails, printing no row,
where the node refuses the word, saying to restart a node started
before it; where the answer names nothing in `weighs`, since no row
of it can then be told whole; and where the node's `weighs` names
what its own build reads none of, saying which words those are.

`Rests` answers which of those machines the node would let its link
with rest, as `{"says", "weighs", "machines", "link_looks"}`: the
judgement, said so it is read before any link rests by it, and beside
it, weighing nothing of it, how many looks each link made. `machines`
names each
by `machine`, in the order of their names, with `keeps`, what keeps
its link, by these names in this order: `lasting`, it is no worker of
the node's, and nothing else is weighed of it; `sessions`, the node
holds a session there that hasn't ended; `parked`, it holds one that
ended and stands still; `unheard`, the machine's own `Machine` wasn't
measured within the three minutes before, was measured more than a
minute ahead of the node's clock, or it is out of reach; `holds`, that
`Machine` says its node holds a program running, or doesn't say;
`runs`, that `Machine` says a worker machine whose harness has a heavy
run running or waiting; `untold`, it says none of its harness's runs,
which is not told and never none, whether the loop that writes them
ended or never ran there; `leaving`, its `Machine`, however old,
declares a leaving before the year 3000, since one from then on is a
provider's word that it keeps the machine for good; `tells`, it tells
the node of a session on a machine the node's own process links none
of, a row that hangs on its link; `starting`, a start the node placed
there is still on its way, for as long as it counts toward that
machine's load; `handed`, a run the node handed on runs there, or was
placed there and waits on the machine's answer; `carries`, a carry the
node asks and has no answer to names the machine, as the one carried
from or to, by what the node holds of its asks, or as the one carried
to or the one asked, by the mark an ask that gave a seat laid, which
outlasts the node, or the machine holds a seat on a quest given for a
carry, or the marks that would say so can't be listed, where the node
shares quests; `unnamed`, no worker machine whose own link is kept names
it in `stands`; and `ground`, it is one of the three worker machines
nothing on them keeps that are kept linked, named or not, so work placed
from the node has a worker machine whose word is fresh, those that say
they have room, under their limits and not saturated, first, then those
with the most memory free, then by name. `keeps` is left out of a
machine nothing weighed keeps, and `rests` is true of that machine and
left out of each other: the verdict is said, never read from a word left
out. `named_by` counts the worker machines that name the machine in
`stands`, left out where none does: only a worker of the node's that the
node links itself counts, by a `Machine` of its own that is not
`unheard`, since a worker machine's names are its reading of its own
marks, only such a machine's way in is the node's own, and one unheard
for minutes may have dropped each link it named; and only where the node
keeps that machine's own link, for what is on it or as ground, since one
whose link would rest takes its word with its link, so two empty worker
machines that name only each other are both kept. A worker machine that
declares its leaving names still, until it goes. What a worker machine
names decides nothing but this: no session, readiness or fact of the
machine named is read from the one that names it. `weighs` names what
the node weighed, by the names of `keeps`: a quest shared with the
machine keeps no link while nothing of it moves, since with no session
or program there nothing reads its copy; a carry asked back of the
machine, a lend that goes through it, a program its node holds parked
and the machine's own load are not weighed yet, so no node is to be
started letting links rest until they are. `says` is the whole in
one line, which names what is not weighed yet. `link_looks` says, by
the name of each of those machines and, under it, by a name of what a
look was, how many looks the node's own link with that machine made at
the hyphae the node shares, since the node started: `rested`, a look
that found nothing stirred and asked nothing of the disk; `narrow`, one
that looked at the hyphae something named and no other; and `whole`,
one that looked at every hypha the link serves. Each whole look is
counted once more by what made it whole, the first of these it meets:
`by_bound`, a file ahead was bound to the other end since the last look;
`by_unstood`, no whole look of the link had stood, as at its first, or
its last look failed; `by_word`, the other end said a word that names no
hypha, or named more than 64 since the last look; `by_waits`, something
waits on the link that is no one hypha's; `by_reach`, the machines the
node's links reach changed; `by_watch`, a watch couldn't say what moved;
`by_gifts_elsewhere`, marks of who was given what moved, each a gift to
another machine than the one the count is under; `by_mark`, a mark
moved that is no such gift, one to that machine or of another kind;
`by_unsaid`, a hypha named is one the link has stopped saying; and
`by_floor`, none of those, but a minute had passed since the link's
last whole look. `read_marks` counts the whole looks that read the
marks of who was given what. A name no look was counted under is left
out, a machine whose link made no look is left out, and `link_looks`
itself where no look was counted, as at a node that shares nothing.
The counts are kept in memory alone, of the machines the node's own
process links: a link made anew counts on under its machine's name,
what was counted of a machine the answer names none of is forgotten as
it is asked, a node started again counts from nothing, and nothing of
them is written or logged. The names under a machine are open, so a
reader keeps one it doesn't know, and `link_looks` is read whole or not
at all: one that is no object holding an object of counts for each
machine reads as not said, and the rest of the answer as it stands.
The reply is made apart
from the node's one thread. `mycelium rests` prints it, and fails,
printing no machine, as `mycelium business` does: where the node
refuses the word, where the answer names nothing in `weighs`, where
`weighs` names what its own build reads none of, and where it names
less than its own build weighs, as a node started on an older build
does, saying to restart it.

A node started with `--rests-links` acts on that judgement, and no
other node does. It judges again each minute, and a machine whose
`rests` was true at every look for ten minutes has its link let rest:
each way in the node keeps to it drops its link and dials it no more,
the machine is marked out of reach with no ending of its link counted,
and it stays in the node's book. The log says so in one line, with
why. Every judge of the node reads such a machine as any out of reach,
so a rest is never evidence of anything. Only `Machines` answers it as
`stopped`, since its link was dropped, by words that end `its link is
let rest`: `mycelium machines` reads that as `rested`, and a balance
counts the machine as one that runs still. The node's health says it a
`stopped` source by the same words, where one out of reach is
`refused`. Where more than one way reaches the machine, each marks it
as it drops, since the way that carried its link may drop last; and a
rest whose machine can't be marked is taken back, its way dialling
again, said in one line, and no rest is asked of that machine for an
hour, said in one more. A machine is marked where no record of its
name reads ready after, or it said nothing of itself there; a
record that can't be read is no mark, and a way whose claim fails
takes back no rest of a machine whose records read unready already.
Where several records are of its name and one reads ready still, its
rest can't be marked, and the log says so as the mark is tried: a
claim or a write that fails is said in its own line and no record
with it. The node names it in no
`stands` it says, and keeps what a worker machine tells of a session on
it, as of a machine it links no longer. A machine at rest is dialled
again, one line in the log saying why: before anything is asked of it
over its link, a start, a run, a lend, a carry, a steer, an end, a take
or how a take went, which waits up to 25 seconds for the link; as a
start, a run or a carry names it, which waits as long; and at a look
where the node holds a session there, a start, a run or a carry of its
own names it, a worker machine beside tells of a session on it, no
worker machine whose own link is kept names it in `stands`, it has
rested an hour, or fewer than three worker machines stand linked as
ground, the one that rested longest first. For a minute after it is
dialled so, each start, run, carry or ask that names it waits for its
link as the first did, and the log's one line is not said again. What is
asked of it over its link, and a run or a carry that names it, waits
only while a way may yet bring the link: where every way kept to the
machine stands aside, its way in having said the machine is stopped, no
dial is on its way, so the wait ends: what was asked is answered as of
any machine no link reaches, and the run or the carry is judged as of
one. A way gives its machine's name itself once a link over it has said
one in this run of the node, and the way the node dials a machine it
made by gives it from the node's book before any link, where a `--via`
or a vias line to that machine gives none until a link over it has said
one. One that gives none yet is counted
to the machine whose name the node keeps over it: among the ways kept
to a machine by the name read as the way is first kept, among those
aside by the name read as it stands aside. The node keeps such a name
over a way through a provider's program alone. A way a line of an
`--ssh-file` gives is counted only once a link over it has named its
machine, and one the node's own `--ssh` gives, which keeps no name,
to no machine. A rest forgotten as a way is kept no longer counts
each way by the name the way itself gives, never the kept one. The
wait as a start names it reads
nothing of which ways stand aside, and ends as it did. No rest is
asked of it in that minute either, and its row counts toward one
only from the minute's end:
its link comes up before its next word is read, and until then its
row says what it said before the rest, which a look between the two
took for a row that rests. The minute runs from the dial being asked
and not from the link standing, so a dial that waits its turn leaves
less of it over the link; ten minutes of looks cover that, where a
pace that rests a row at one look would not. So a session a machine
at rest gains by a
road that is not the
node's, as a carry between two worker machines brings one, is heard
within a minute of a worker machine beside telling of it, and a run
there, which no machine tells of another, within the hour. A row on its
way to a rest that comes to be kept is said in the log with what keeps
it. No rest is taken while an ask that names the machine and waits for
its answer over its link is unanswered: the rest is taken back, the link
stands, and the log says so in one line. What a round asks for the word
alone of how a take went, a strand asked of a quest's keeper and what a
lend streams once it is answered hold no rest off. A rest goes with the
way that waited on it, so a machine the node made and let go while it
rested rests no more, and one made again under its name is linked as
any; where two ways reach one machine and one is kept no longer, the
other dials at once, said in the dial's one line, and what names the
machine waits for the link
it brings; where no way is left, what names it waits no longer for
a link dialled out of its rest, and the hour in which no rest is
asked of it is over. A start that waits for a machine at
rest says in the log that its link was let rest, where it says of any
other that it dropped lately. Nothing of a
rest is kept across a start of the node, which dials every way it is
given. Not dialled first yet: a machine a quest is shared with by
name, which nothing is asked of over its link.

A `Present` connection counts the process at its other end, as the
kernel names it, present until the connection closes; then every session
that process owns is ended at once. It says nothing more, and a later
`Present` from the same process takes its place, so the earlier one's
close ends nothing. A process no longer there, or one that is present
again, is let go of. A node that can't tell which process connected
refuses.

A `Joined` connection is a join's word, from a terminal here or from
the command another machine's link key runs here, that the
session it joins on machine `on`, held there as `held` or a
conversation `conversation` of pi host `host` there, runs in `window`
here (`terminal`, `id`, `within`, `app_id`). Until the connection
closes, the node lists that session in that window, with `joined_at`
as when the word came; of two joins standing in one window, the same
`terminal`, `within` and `id`, only the later puts its session there,
and the earlier's is in it again once the later goes. A join may
name this machine itself as `on`, of a conversation a pi host here
holds: it puts no session in a window, since a session here keeps
the window its holder or its own presence says, and it takes no
window from a join of a session elsewhere, however late it came. The
node counts such joins, how many of a conversation stand and when
the last of them left, for the `asked` of a sprout that conversation
asks (`"Sprout"`), keeping when the last left of the 256
conversations to lose theirs latest, and nothing of any across its
own start. Only the
person's own login says one, so an agent's is refused, as is one
naming neither a held id nor a host and conversation, one with a
word or a window written past 65535 bytes, and one past the 256 joins
of this machine's own a node keeps. It says
nothing more. `mycelium attach --on` and
`--through` say it as they join, from kitty's `KITTY_WINDOW_ID`,
`KITTY_LISTEN_ON` and `MYCELIUM_APP_ID`, while the join runs, saying
it again after the node comes back, after a second doubling to thirty,
and nothing more where the node refuses it; a hold's program says
none, since its holder says the windows joined to it.
`mycelium attach --host`, and an `attach` naming a cell that a pi
host here holds, say a join of a conversation a pi host here
holds, the same way and from the same variables, naming this
machine as its node does: each asks the node that name first
(`"Machine"`), again after a second doubling to thirty where the
node can't be reached or doesn't answer within five seconds, and
says no join where the node answers anything else. In a terminal
that names no window it says the window `unnamed`, whose `id` is
its own process number. One that is a hold's own program, as a
window's session is, says its join only while that hold counts a
terminal joined to it: it lets the word go as the last leaves and
says it again as one comes. It says it throughout where its
hold's record says no count or can't be read, and where it is no
child of its hold's holder, as one a held program started. One a
link's key asks for another machine says its join the same way, by
the command that key runs here, in no terminal of this machine's:
a view through a pi host taken from another machine is counted by
the node of the machine that host is on. That node judges the
command the key ran, as it judges any process at its socket, and
nothing of who asked it on the other machine; a join begun by a
build from before this says none until it ends. It is counted
until that command ends, so one whose other machine went away
without closing its connection is counted until this machine's SSH
ends the command. A join may say `afar`, that it is such a view:
`machine`, the machine it is from, shaped as a machine's name, and
`person`, true where that machine said the view is the person's and
left out otherwise. A node reads it, and
nothing of mycelium's says it yet: the command a link's key runs
here is to, once every node reads it, and until then a view from
another machine is counted as a join of this machine's own, whoever
looks on there. A view that says `afar` is counted apart from this
machine's own joins, 64 from one machine and 256 from all at the
most, and one past either is refused in words that say which and
that one more is counted once one of those ends, as is one whose
`machine` is shaped as no machine's name. One said the person's is
counted as a join here is. While one stands that none said whose,
the node says neither `joined` nor `unjoined_since` of its
conversation, since that view may be an agent's or the person's,
and says them again once it has left, `unjoined_since` then being
that view's end where no other stands. A
terminal another machine joins to a hold whose own program is
such a join is counted all the same, since that hold counts it as
it does any other. A window
joined to a holder says `joined_at` too.

A `Carry` connection is how the end of a link another machine dialled
carries what its node asks of that machine. Whoever carries them is
handed every ask the node makes of that machine and answers each as
that machine, so the node takes a `Carry` only from a process that
the kernel's own word of it proves the end of its link with that
machine, never a word it says: one that may speak as a link's end,
which none below pi, in an agent's unit or in a fence is, and that
holds this node's claim on that machine, as an end does while its
link runs. No session's claim is counted against it, as one is for
a relay's proof: a session writes its own and may name any process,
so counted here it could cost a machine its links. What it then
hands as `hands` is judged apart, as it was, a session's claim
counted there still. One link holds a
machine's claim at a time, so while a link the node keeps, or
another end, holds it, no other process is taken to carry that
machine's asks. It is judged once, when it asks to carry. The claim
is read under the node's own state folder, so an end told a state
folder of its own (`--state`) holds its claim elsewhere and carries
nothing. Nor does an end barred from gaining privileges, even where
its node is barred too, as one a fence's program starts is, nor one
that sees other mounts than its node does, nor one the account's
service manager started outside the node's own unit, nor one whose
control group can't be read: the refusal names which. Where
the kernel's own folder doesn't tell a machine's processes, as on a
Mac, no claim can be read of one. There, where a person works, the
node takes a `Carry` from its own process or one judged the
person's, as an end an ssh login runs is: it isn't held to the
machine it names, and a process that left the session that started
it is judged the person's too, since the names of its forebears are
all that tell a session's process from the person's there. Where no
person works there it takes
any, as before a `Carry` was judged. Any other process is answered
an `Err` that says why, on a Mac with the step that judged it no
person's, which the log says once an hour however
many are refused, and is handed nothing: the link that reached the
machine before is the one still asked. The node
writes each ask as
`{"ask", "asked"}`, where `asked` is `{"Start": start}`, `{"Reopen":
start}`, `{"Steer": {"address", "steer", "checked"}}`, `{"Hypha":
{"quest", "document", "by"}}` for a quest asked of that machine,
`{"Senses": {"source", "units", "after", "fences"?}}` for what a worker
machine asks that machine to tell it of a source, `fences` left out
where its node hands none and dropped unread by a link built before the
word, `{"Chemosense": {"asked": {"words", "most"}, "by", "held"?,
"below"?, "session"?}}` for a chemosense asked of that machine
([Chemosense](the-socket/chemosense.md#chemosense)),
`{"Run": run}` for a command to run
there, `{"Take": {"kind", "path", "passed"?}}` for a build that machine
is asked to take, `passed` being `true` where the node proved the build
and passes it on, `{"Stays": {"lift"?}}` for a mark that machine is
asked to lay or lift, `{"Unbegun": {"session", "held"?}}` for an
arrival that machine is asked after,
`{"Regrow": {"session", "by", "asker"?}}` for a session of that
machine it is asked to regrow, `{"Stops": act}` for a stop's
record that machine is asked to keep or drop, `{"Weigh": {"start"}}`
for an arrival that machine is asked whether it would let,
`{"Stands": {"sessions"}}` for sessions that machine is asked how
they stand there, `"Sessions"` for that machine's own sessions as
its node says them, `{"StartsOf": act}` for the starts agents ask of
that machine, to stop, resume or list, or `{"StartsOf": {"machine",
"act"}}` for those of a machine it names,
`{"Entries": {"session", "after"?, "follow"?, "last"?, "before"?,
"lean"?, "asker"?}}` for a session's
entries that machine is asked to say, `asker` the id of the session
that asks them where one does, or `"Update"`, and the
link writes back `{"ask", "reply"}` with the other end's reply. Beside a
`Start` whose asker waits only so long the node writes `"within"` too,
how many milliseconds more that asker waits as the line is written,
which the link says on the start's frame (A Link, line 8); a link
from before this drops it unread.
The link writes `{"hands": hands}` too, the last lend the other end
handed it, as it connects and each time it is handed another, which
the node takes as `Hands` from that machine (Borrowing a Lend); a
node that refuses it says why in its log, once for each reason.

The words a link says as it connects, each `true` or `false`,
written after `machine` in alphabetical order and read by name:

- `beside`
- `braked`
- `carries_starts`
- `chemosense`
- `copies`
- `entries`
- `entries_as`
- `feeds`
- `held`
- `hyphae`
- `joins_back`
- `lays_ahead`
- `machine_moved`
- `moves`
- `regrows`
- `reopens`
- `runs`
- `senses`
- `sessions`
- `settles`
- `settles_landed`
- `stands`
- `starts_named`
- `starts_of`
- `stays`
- `stood`
- `stops`
- `takes`
- `unbegun`
- `uses`
- `weighs`

A link says `reopens` as it connects, since one older can't read a
`Reopen`; to one that doesn't, the node hands none, and answers it
itself as `<machine>'s link here is too old to carry a reopening`.
A link says `hyphae` likewise, since one older can't read a `Hypha`,
and to one that doesn't the node answers a quest's ask itself as
`<machine>'s link here is too old to carry a quest's ask`. A link
says `senses` likewise, since one older can't read a `Senses`, and to
one that doesn't the node answers such an ask itself as
`<machine>'s link here is too old to carry what a room senses`. The
link a worker machine holds to the machine that made it is one that
machine dialled, and its end there is whichever build the worker
machine's way in runs. Where that is the machine's image's build, the
machine asks what it senses only from an image whose link says `senses`;
where it is the build the machine's node took, the machine asks from a
take of one that does. That machine's own end is kept in its node, and
takes one where it says `senses` in its hello. A link says
`chemosense` as it connects too, since one older can't read a
`Chemosense`, and to one that doesn't the node answers such an ask
itself as `<machine>'s link here is too old to carry a chemosense`.
A link says `regrows` as it connects too, since one older can't
read a `Regrow`, and to one that doesn't the node answers such an
ask itself as `this machine's link with <machine> is from before a
link could carry a regrow: ask it there`.
A link says `machine_moved` as it connects too, which names no ask:
that it reads the line a node writes as what its machine says of
itself moves, `{"machine_moved": {"here", "lacks_sum"}}`. Its `here`
is the word held by the file that marks whether the person is here,
`here` or `away`, and its `lacks_sum` a number that sums what the
node's queue's record says a session started on the machine would
lack (its `room`'s `lacks` and `lacks_unsaid`, below). Each is null
where the node read none, and never left out; a word of `here` the
link's end doesn't know it reads as null. The sum is compared for
sameness alone, with the sum of what the link's end last said its
machine lacks, and is never read as a count or a list: a whole number
below two to the fifty-third. The line names no machine, no session
and nothing lacked. The node writes it each time it wakes the links
it keeps in its own process for such a move, and as a link connects
where it has said one, the last alone. The link's end then says its
machine anew where either is another than it said last, and asks its
node what the machine is only then, once for each reading. To a link
that doesn't say `machine_moved`, one from before this word among
them, the node writes no such line, since one older reads it as none
of a node's lines, and that link's end says its machine at its next
keep.
A link says `sessions` as it connects too, since one older can't
read a `Sessions`, and to one that doesn't the node hands none:
whoever asked of that machine's own sessions hears that it is
reached here by a link from before it carries the ask (the `end`
kind, below).
A link
that can't read a line ends its connection, and every ask waiting on
it hears the link dropped, so the node answers such an ask and writes
the link nothing of it. A link says `runs` as it connects too,
since one older can't read a `Run`, and to one that doesn't the node
answers a run itself as `<machine>'s link here is too old to carry
a run`. A run's `reply` is the link's own, given as it asks the
other end and before that end says anything:
`{"Ok": {"Running": {"machine"}}}`, or an `Err` where that end is
too old to be asked one or the link drops first. The link writes
`{"ask", "ran"}` a line for each `Ran` the other end says, before
that reply or after it, the last its `Exited` or `Failed`, and no
more than eight ahead of those the node wrote `{"took": ask}` for,
one as each piece goes into the backlog of four its asker reads
from, so a run writing faster than its asker reads waits. Once that
asker hangs up the node writes `{"unrun": ask}` and the link lets
the run go. The node keeps eight pieces waiting to go on, and lets
go the run of a link that writes one more while it does, too; its
asker hears that the run was let go before it ended, as the asker
of a run still going hears once the connection ends. A link says
`feeds` as it connects too, since one older can't read a run's
input; its process is the build that started it as the link was
dialled, which may be older than the node's: each minute the end
looks at the `mycelium` its search path names, and where that is
another build, and doesn't say that an end started then would run
as this end's own, it ends for its dialler to start one anew
([A Link](a-link.md#a-link)). So a link's end follows what that
path leads to, and not what its node runs. To a link that doesn't
say `feeds`, the node answers a run that is fed itself, which its
asker reads as
`the link <machine> dialled to <here> is run on <here> by a build
from before one fed a run over a link another machine dialled, so
nothing was started and none of its input was sent: what mends it is
what starts <machine>'s link on <here> running a build that feeds
such a run, which is for whoever keeps <here> to bring about; a link
that sees its build replaced ends by itself and <machine> dials
again unasked, and where this is still answered then, <machine>
dialling <here> again is for whoever keeps <machine>; asking the run
again changes nothing until then:` and who to tell. To one that
does, the node hands a fed run as any other,
its `"fed"` as it came, and its input after it: the link writes
`{"fed": ask}` each time it takes one more piece, first once its
end took the run to ask, its `reply` an `Ok`, and again as each
piece leaves it for that end, and the node writes
`{"feed": ask, "piece": piece}`, `piece` a `{"Piece": base64}` or
`"End"` as at the socket, only against that word, the first too.
So, of a link that writes that word only as it takes a piece,
one piece at most waits in the link's process, ahead of the
other machine's word that it takes one; where that machine's node
refuses the run, that piece reached the link's process and none
crossed the link. A fed run's input so goes to whoever holds that
machine's `Carry`, as every ask the node makes of that machine
does. A `feed` written with no `fed` before it has the
link let the run go, its asker told that a piece came out of turn.
One whose piece isn't base64 has the link let the run go too, that
machine's end hearing the input stop with no end said, and its
asker told that the run was stopped before its input ended, may
have acted on what it read till then, and who to tell: only the
node's own code can write such a piece. One for a run that ended
or was let go is dropped. A `fed` written of a run the link
hasn't answered is paid no piece, and the node's log says so once
a run. One
written again while the node still waits on its asker for the piece
the first is owed is paid nothing more. One the node reads after
that piece went is paid the next, whether or not the link had taken
the piece: the word names no piece, so the node can't tell a word
said twice from the next turn. One read as that piece goes is paid
either. A link's process of this build counts one piece owed
however often it wrote the word, so the piece a second word is
paid reaches it out of turn and it lets the run go, in words that
say the node sent a piece before the link said it takes one.
The node waits 180 seconds (`SILENT_AFTER`, the time a link
may be silent) for each `fed`, the first from when it hands the link
the run and each after from the piece it said; then it has the link
let the run go, and the run's asker
reads as its end that the machine's end of the link, which stood,
said no word, for how long, and whether a piece went before, so
whether the run may have acted on one. A run the link never
answers doesn't wait so long: its asker is answered first that the
machine didn't answer, and the run is let go at the link then.
The run's end, its
asker's hang-up or the connection's ends the wait sooner, and the
node then lets go where the input came, whether or not its asker
says a piece more. A node from before
the word hands a link
no fed run, so no link writes it a `fed`. A link says
`takes` as it connects too, since one older can't read a `Take`,
and to one that doesn't the node answers a take itself as
`<machine>'s link here is too old to carry a take`. It says `stood`
the same way, and to one that doesn't the node answers an ask of how
a take went as `<machine>'s link here is too old to carry how a take
went`. A link that sends that ask on only to an end something held
to its name says `held` besides, since one from before that hold
stays up as its node takes a newer build and would ask any end; to
one that says `stood` and no `held` the node answers `<machine>'s
link here is too old to be asked how a take went`. A link says
`stays` as it connects too, since one older can't
read a `Stays`, and to one that doesn't the node answers that ask
itself as `<machine>'s link here is too old to carry a brake's word`.
Each word from here to `entries` has a paragraph of its own, in
alphabetical order.
A link says `carries_starts` as it connects too, since one from
before it would pass on the carry a lane's starter asks with its
starter unsaid, as a program's, and to one that doesn't the node
hands no such carry and answers its asker `this machine's link
with <machine> is from before a lane's starter could ask its
carry, so <machine> was asked nothing; ask again once that link is
made afresh`.
A link says `joins_back` as it connects too, since one from before
it can't read a `JoinBack`, and to one that doesn't the node answers
that ask itself as `<machine>'s link here is too old to carry an ask
to join a window back`.
A link says `lays_ahead` as it connects too, since one from before
it can't read a `LayAhead`, and to one that doesn't the node answers
that ask itself as `<machine>'s link here is from before this ask,
so <machine> was asked nothing and laid no pass; send nothing ahead
and carry without a pass`.
A link says `moves` as it connects too, since one from before it
can't read a `Moves`, and to one that doesn't the node answers that
ask itself as `<machine>'s link here is from before this ask, so
<machine> was asked nothing of the moves it holds`.
A link says `settles` as it connects too, since one from before it
can't read a `Settle`, and to one that doesn't the node answers that
ask itself as `<machine>'s link here is from before this ask, so
<machine> was asked nothing and let no tree go; ask again once that
link is made afresh`.
A link says `settles_landed` as it connects too, since one from
before it can't read a `SettleLanded`, and to one that doesn't the
node answers that ask itself as `<machine>'s link here is from
before this ask, so <machine> was asked nothing and took no scratch;
it is asked again once that link is made afresh`.
A link says `stands` as it connects too, since one older can't read
a `Stands`, and to one that doesn't the node answers that ask itself
as `<machine>'s link here is too old to carry an ask how sessions
stand`.
A link says `starts_named` as it connects where it reads a
`StartsOf` that names the machine whose starts they are. To one that
doesn't, which reads that line as none or as an ask of its own
machine's starts, the node hands only the ask that names none, and
answers one that names a machine itself, `too-old` with `<machine>'s
link here is too old to carry an ask of a room's starts`.
A link says `starts_of` as it connects too, since one older can't
read a `StartsOf`, and to one that doesn't the node answers that ask
itself, `too-old` with `<machine>'s link here is too old to carry an
ask of a room's starts`.
A link says `stops` as it connects too, since one older can't read a
`Stops`, and to one that doesn't the node answers that ask itself,
`too-old` with `<machine>'s link here is too old to carry a stop's
record`.
A link says `unbegun` as it connects too, since one older can't read
an `Unbegun`, and to one that doesn't the node answers that ask
itself as `<machine>'s link here is too old to carry an ask whether
an arrival began`.
A link says `uses` as it connects too, since one older can't read a
`Uses`, and to one that doesn't the node answers that ask itself as
`<machine>'s link here is too old to carry an ask what sessions
use`.
A link says `weighs` as it connects too, since one older can't read
a `Weigh`, and to one that doesn't the node answers that ask itself
as `<machine>'s link here is too old to carry an arrival to weigh`.
A link says `entries` as it connects too, since one older can't
read an `Entries`, and to one that doesn't the node answers that ask
itself as `<machine>'s link here is too old to carry a session's
entries`. A link says `entries_as` as it connects where it hands on
which session asks them, since one older reads the line passing
over its `asker` and its end asks the entries as the person's own;
to one that doesn't the node answers an ask that names one itself
as `<machine>'s link is too old to carry entries asked as a
session; it carries them once this machine's way in starts a newer
build and that machine dials again; until then ask the quest of
the session they are of`.
Such an ask's `reply` is the link's own, as a run's is:
`{"Ok": {"Entering": {"machine"}}}`, or an `Err` saying why the
other end is asked none, as where it is too old to be asked one or
the link drops first. The link writes
`{"ask", "entered"}` a line for each `Entered` the other end says,
the last the one that ends them, and no more than eight ahead of
those the node wrote `{"took": ask}` for; once the asker hangs up
the node writes `{"unrun": ask}` and the link lets the ask go. An
ask is a run or a session's entries under the one number, so those
two words serve both. The node keeps eight pieces waiting to go on,
and lets go the ask of a link that writes one more while it does;
its asker hears `{"Failed": "the entries asked of MACHINE were let
go before they ended: its link here dropped, or said more of them
than was taken"}`, as the asker of entries still being said hears
once the connection ends.
A link says `beside` as it connects too: its end holds a take its
node says was asked by name (`named`, which the node says of a take
of `mycelium` it let by only for naming the machine asked among the
machines it goes onward to) to a worker machine beside this one (Taking
a Build), which an end from before that hold sends on whatever the
machine is. To a link that doesn't say it the node answers such a take
itself as `<machine>'s link here is too old to carry a build asked of it
by name`, and hands it every other take as before. A link says `braked`
as it connects too: its end asks such a take only of an end that says
`brakes` (A Link), which an end from before that asks of any worker
machine beside. To a link that says `beside` and not `braked` the node
answers such a take itself as `<machine>'s link here is too old to be
handed a build asked of it by name: its end would ask one of a room that
doesn't say it holds it. It runs the build this machine's way in started
it as when <machine> dialled, and is renewed as <machine> dials again
once that way in starts a newer build`, and hands it every other take as
before. So a worker machine whose node is this build or newer asks a
build by name of a machine beside it, and is handed one to ask, only
where the machine that was dialled started its end as a build that says
both words (see below, of a worker machine whose link here is older than
a carried take). A node from between `beside` and `brakes` holds to
neither (A Link), so the mark of a worker machine whose end is older
than `brakes` is safe from a take by name only once no machine beside it
runs such a node. The link that is
too old runs on the machine that says so, where the named machine's
dial started it, so this machine is the one to renew, not the one
named. A take's
`reply` is the other machine's, as each ask's is, but for one: a
machine that takes a build of mycelium restarts its node, and its
end of a link it dialled is kept in that node, so the link may drop
before the answer crosses, and the link here then answers
`the link dropped before it answered`. The node gives a take's asker no
such refusal: it hears that the machine may have been asked and that no
answer came, as it does where this machine dialled, and the take is
answered by the machine's `taken` fact once its link is back. The
asker of a carry is given no such refusal either, and hears the
same: the machine asked may carry on though its link dropped. A link
that dropped as it was handed the take, having written the other end
nothing, answers in the same words, so the node can't say that the
machine was asked, only that it may have been. The connection lasts
until either hangs up, or until another link reaching the machine
takes its place; an ask still waiting then hears that the link
dropped.

A `Health` connection is how the end of a link another machine dialled
says this machine's own health in its facts. The node answers with the
health it keeps, or `null` while it is unknown, then again each time it
moves, until the client hangs up or sends anything more. A node too old
to know the request refuses it, and the link says no health.

A session's `state` is `busy`, `idle`, `ended`, or `unreachable` while
no link reaches its machine. One out of reach says since when under its
`presence`, as `unreachableSince`, in milliseconds since the epoch:
the mark The Store tells of, laid in the copy this machine keeps
of that presence as its link dropped or as the node next started
or stopped. No key of the record's own says it, so it is said only
of a session elsewhere, and it may read up to a day ahead of this
machine's clock. Its `address` is the first its presence lists.
Another machine's session whose presence lists none, as a worker's kept
without each name another session holds may, is listed going by its
`id`, so it is seen where it is kept. An id as the mesh writes one,
with its dashes, is no address a steer takes, so no secret ask is run
for it, and from fenced ground only the person reopens it. Every other
reader takes it as a named session of its machine: a carry of its quest
counts it, a start resuming a parked one finds it by its id, and a steer
takes an id a worker spelled with letters and digits alone. A presence
of this machine's own that lists none is no session. Beside its `id`,
`address`, `machine` and
`groups`, it carries what its presence says of it: its `quest` by id
(or, from an older presence, the quest
among what it owns), what it `wants` of
its person (`kind`, `since`, `said` and, where it says more, the
whole text it `asked` in; and, each left out where its presence says
none, the want's `id`, `<kind>@<since>`, a name of at most 200
characters; the `ask` it may be answered by, in the harness's names:
`choices`, 16 at most, each a `value` of at most 200 characters and,
where it says them, a `label` and a `description`, each cut to 200,
and what picking it bids of a post in the person's name, a `bid` of
exactly a `change`, held as a bidding's is, a `mode`, `post`,
`show` or `decline` ([Biddings](the-socket/biddings.md#biddings)),
and, where the choice is offered on one, the `showing` a pick bids
on, 64 lowercase hex letters as a bidding's is,
kept whole or left out with its choice standing, which the node
carries and bids nothing by (a node from before this leaves it out,
and one from before `showing` leaves out a `bid` that names one);
then the value it `recommended`, whether it takes the person's own
words as `allowOther`, and `raised`, the count of its raising, from 1
to 2^53 - 1, an ask that offers more choices, or a choice that says
no such value, being left out whole and never the want, and the look
an ask stands for never said; the `panel` a session whose harness
draws nothing would have drawn of it, for the window that reads this
record to draw: a `title` of one line and at most 200 characters, its
`body`, a list of lines as written and never wrapped, each with no
control character but the tab and each counting its characters and one
more, to 32,000 at most, and `cut`, how many lines its session left
out past that, from 1 to 2^53 - 1, a body that is no such list or
counts past it being left out whole, its title and its count with it,
and never the want, and a node from before this word saying none;
and `held`, `answer` and `rehearsal`, each `true`
or left out) while it waits, the `landings` it
says it made lately, newest first (each `at`, `ref`, a one-line `what`
and, when it means something to its person, `person`; one that is an
approving review its session posted on another's change says so as
`approval`: the `change` approved, its `author` and the `review`'s id
where its host gave them, the person's line it went `on`, cut to 200
characters, and, once its session was asked to take it back,
`withdrawn` with its `at` and `how`, `dismissed` or in words why it
was not, the landing said again under the same `ref` and `at`; one
that is what else its session posted on a change in its person's name
says so as `posted`: its `kind`, `review` or `remark`, the `change`
posted on, cut to 300 characters, its `author` where it was read, cut
to 100, a review's `verdict` where it gave one, `comment`,
`request-changes` or `approve`, what lets its session post `on` its
person's behalf, `line`, `start` or `list`, and how many `posts` it
stands for, a whole number to 4294967295, the three words each kept
as said where it is 1 to 64 characters, known here or not, and an
`author` or a `verdict` said as null read as one not said; any it
can't read, one whose `approval` or `posted` it can't read among
them, is left out), what its plan is `doing` (its `plan` by id, the
`item` it works
on by number where it says one, the `next` thing it does and what it
`chose` last where it says, each a line of at most 120 characters, and
the `at` it said so; a `doing` it
can't read, or whose line is longer, is
left out whole), its latest `events`, newest first and at most 20 (each
`at`, its `kind` as `commit`, `push`, `pr`, `merge` or `stage`, `where`
as a repository's key or a quest's id, and a `title` cut to 120
characters and then, cut or not, ending in no space, no joiner or
non-joiner left joining nothing and no Khmer coeng with no letter to
subscript, so a title of those alone reads as empty, its event kept;
each node cleans a title as it reads the presence, so two running
different versions may say one event's title apart; any it can't read
is left out), and the `window` it
runs in (`terminal`, `id`, `within`, such as a kitty window's id and
kitty's socket, and `app_id`, the app id its window was opened with,
where its opener said so in `MYCELIUM_APP_ID`, which names the same
window in the compositor's list, and `joined_at`, an RFC 3339 time,
where whoever keeps the window says when it was joined). A window is
gone to on its own machine, so a session of another machine's has a
`window` only where a join from this one says it runs in it (`Joined`,
in The Socket): the window of the newest join of it standing here that
no later join stands in, or none. A session a
holder keeps, as one started with `mycelium holds add -- pi` is, says
`held`: the id `mycelium holds ID attach` takes it up by on its
machine. It is
known by the holder's program being the session's own process, which
only its own machine sees, so a link carries it with the presence.
What `held` proves is by who may write a presence on its machine.
Where a machine's sessions run as another account than its node, as
a worker machine's do, a presence is said on the worker socket (The
Worker Socket): the node drops what it says of its own `owner` and
`wake` and writes `wake` from the hold the kernel shows the
connection's process in, so `held` there is the kernel's word. Where
node and sessions are one account, as on the person's own machine, a
presence is a file any process of that account writes, and `held` is
the hold whose program the file's own `owner` names as its process,
or for a parked session the hold its own `wake` names: the
presence's word and no more. KNOWN WRONG: a process of that account
that writes a presence naming a hold's program is listed as held
there until the session's own program writes the file over. A reader
that takes a session as a hold's by its `held` is sure of it on a
worker machine and only narrowed on one account, and the harness
knows the session a start of its own began by the id it named in
that start's command alone, holding its presence to no `held`. No
cure is owed for it: a presence said on a socket there too would
prove no more, since the node would keep it as a file in the folder
every process of its own account may write, and can't tell its own
write there from another's. So on one account `held` narrows which
hold a session runs in and is never proof of it. A
held session says `started_by` where a book of starts names who asked
for its hold: this node's, for a start asked of it here or relayed to
another machine, else that machine's node's, as its link carried it.
A start relayed is counted toward its starter only where it was
asked. The machine it began on says the cell its book's line keeps
as asking it. Of a start it took as its maker's, that is the cell
its maker's node said asked; of one a worker machine beside it
relayed, the cell the relay named, where a link's key proved the
relay; and of a start that brought a session in or back, none. It
says that cell as the hold's starter, to its own readers and to a
link's end that asks, and weighs nothing by it: it ends no hold for
that cell, tells it of none and counts no start toward it. A carry
of the session in that hold keeps the cell on its line as the
starter the session leaves with, and the machine it lands on books
it the starter of the hold there (A Held Session). So a
reader takes no `started_by` it reads as leave for anything: which
cell may end a hold, read what it holds or have a start counted
toward it is a node's to answer, by its own book. A held session says
`owner`, `starter_quest` and `made_by` where the same book names them,
as a start's `owner` and `made_by` below say, and `asked_by` where
that book's line says who the node that counted the start found
asking it (below).

A session says its `mission` where its presence says one: why it
exists and what ends it. A mission is an object of exactly five keys,
no more and no fewer, a key written twice read by its last value,
since a presence is read as JSON before its mission is judged.
`purpose` is one line of at most 240 bytes of
UTF-8, not empty, with no control character and no line or paragraph
separator in it, and no character that hides or turns its line, each
refused in words that name its kind and never the character:
a direction-turning character (U+061C, U+200E, U+200F, U+202A to
U+202E, U+2066 to U+2069), a tag character (U+E0000 to U+E007F),
an unseen character, which is any other that draws as nothing, a
filler and a variation selector among them, and any of Unicode's
66 noncharacters, which no font draws (U+00AD, U+034F, U+115F,
U+1160, U+17B4, U+17B5, U+180B to U+180F, U+200B to U+200D, U+2060
to U+2065, U+206A to U+206F, U+3164, U+FDD0 to U+FDEF, U+FE00 to
U+FE0F, U+FEFF, U+FFA0, U+FFF0 to U+FFFB, U+FFFE, U+FFFF, U+1BCA0
to U+1BCA3, U+1D173 to U+1D17A, U+E0080 to U+E0FFF, and the last two
points of each plane past the first, U+1FFFE, U+1FFFF, U+2FFFE,
U+2FFFF, U+3FFFE, U+3FFFF, U+4FFFE, U+4FFFF, U+5FFFE, U+5FFFF,
U+6FFFE, U+6FFFF, U+7FFFE, U+7FFFF, U+8FFFE, U+8FFFF, U+9FFFE,
U+9FFFF, U+AFFFE, U+AFFFF, U+BFFFE, U+BFFFF, U+CFFFE, U+CFFFF,
U+DFFFE, U+DFFFF, U+EFFFE, U+EFFFF, U+FFFFE, U+FFFFF, U+10FFFE,
U+10FFFF), or a format character, which is any other of
Unicode's category Cf, where an Arabic number sign is (U+0600 to
U+0605, U+06DD, U+070F, U+0890, U+0891, U+08E2, U+110BD, U+110CD,
U+13430 to U+1343F). Of two kinds in one line the first in that
order is the one said, after a control character and a separator.
A variation selector of U+FE00 to U+FE0F is refused only where it
follows no character it could draw: at a line's start, after an
ASCII character, a space or a braille blank (U+2800), or after
another selector. So an emoji drawn by
U+FE0F is kept, unless it is a keycap, whose digit is ASCII, and
an emoji joined by U+200D is refused with them. `end` is
an object of exactly one key, in one of two
forms: `{"when": TEXT}`, TEXT a line held as `purpose` is, or
`{"standing": "keeper"}`, `{"standing": "owner"}` or
`{"standing": "lead"}`, and no fourth. `by` is `starter` or `cell`.
`at` is a real moment in UTC, written exactly as JavaScript's
`Date.prototype.toISOString` writes one, as
`2026-12-12T15:56:00.000Z`: 24 characters, with its milliseconds and
its `Z`. `changes` is a whole number from 0 to 9007199254740991, which
is 2^53 - 1, written with no fraction and no exponent: no float and
no string. A presence with no `mission` key at all says none, which
is no fault, and the log says nothing of it. One whose `mission` is
anything else, a `null` among them, carries no mission: its session
is listed with none, and every other word of that presence stands as
if the key were not there.

A refused mission's why is in the log of the node that lists its
session, once for a session and a way it failed, and the writer
learns of it by reading its own record, which has none. The same
session failing the same way again says nothing more, and failing
another way says that way once, for as long as the node holds that
session's presence: once it holds it no more, the session ended and
its presence let go or a link having dropped it, which a node takes
only from a judgement that read every presence there was to read
(below), a session that
comes back failing is said anew, though no sooner than ten minutes
from the last line said of it, so one whose presence leaves and
returns at every reading says a way once in ten minutes. A node
keeps what it said of 1,024 sessions that left, at the most, each
for those ten minutes, and of more forgets first the one said
longest ago. Each is said anew by a node started again.
The line names the session by its id and the way in the
node's own words, which name the key, as `mission.end holds two
keys`, and never what the mission held: of a line too long it says
only that it is longer than 240 bytes. A node says 512 such lines in
any ten minutes and no more, whatever sessions they are of, since a
session's id is its writer's to pick: one past them is held back,
its session keeping its place, and the log is told how many were
held back and counted in no such line before since this node
started, once in ten minutes.
A line held back is said once it may be, the one held back longest
first, where its session's presence stands and fails that way still;
of a session that left first, that count is all the log holds. A
node keeps what it said of
1,024 sessions at once and no more: while it keeps that many it says
no other session's, saying so once, and again only after it has had
room and filled again, ten minutes or more from when it last said
so; a session among them is still said a way it
has not failed in before, and one that went unsaid is said once a
presence has gone and left it room. What a node said of a session
leaves that room at a judgement of the sessions that
read every presence there was to read and held that session's no
more. Both wait for such a judgement: a session is let go, and one
unsaid is said, no sooner than the next that read every presence.
One that came up short says nothing of the presences it
lacks, so it lets nothing go, and while judgements come up short a
node that keeps 1,024 goes on saying no other session's. One that
read a presence's file still there as no presence, as one caught
while it is written again, can't say whose file that was, so it
lets go only a session that such judgements have lacked for ten
minutes: a file that never reads, as one cut short that its writer
left, holds a session's place ten minutes past its presence and no
longer, and a session let go so whose presence is read again,
failing still, is said anew. Each node that
lists a session judges its mission so, from the presence it holds of
it: a link carries a presence's words as its session wrote them, and
no node's judging of them (A Link). A stub of a session says its
mission only where that is one of this shape, as its session said
it, and the node it lands on judges it as any other; a stub from a
node from before this, one of a session on a quest kept home and
one passed on of another machine's session say none.

A reader takes a record's `mission` and never `presence.mission`,
which is the unjudged word: a record's `presence` is its session's
own writing, where the key stands as it was written whether or not
it was kept. `by`, `at`, `end.standing` and `changes` are the
session's own claim, and decide nothing a reader does for anyone but
that session. A mission moves no `told`, the digest a shut launcher
wakes on, since a launcher draws a mission only while it is open and
a mission's `at` and `changes` move with every edit its session
makes: a session's record says the same `told` with a mission, with
another and with none, and its cell's record says no `told` at all
(The Daemon Interface), so a reader that draws a mission, as a
launcher does on its session's row while it is open, reads the record
when it draws.
A wider mission, a sixth key or a longer line, is a change every
reader and writer takes together, since an older node refuses the
whole mission.

A narrower one, a character more that a line may not hold, is no
such change: nodes take it one at a time, in any order. Each node
judges the presence it holds by its own build, a link carrying the
presence as it was written, and what this crate reads a record's
text with, as `mycelium networks` does, judges its `mission` again
by its own. So while builds differ, a
session whose line holds a character only the newer refuses is
listed with its mission by an older node and with none by a newer,
whose log alone says why; a newer reader of an older node's record
reads no mission, and no log says so; and nothing but that mission
is refused by either. A reader rests on a line holding no such
character once the node it asks is of the newer build.

A session a boot ended says `returning` while its own machine's
node keeps a line of the hold the boot ended it in (A Held Session),
`{"state", "was", "hold", "why", "said", "begins", "cause", "ran"}`,
and
says none where that node brings nothing back for it. `state` is
`waits`, not begun yet;
`asked`, the node asked a start of it in this boot and the start
was held; `failed`, refused for good until its machine next boots;
or `let-go`, the node keeps no line of it any more and begins it
nowhere, since it runs already, was carried away, or another session
stands by its address. `was` is the hold the boot ended it in, and
`hold` the hold that resumes it now: each a hold's id and nothing
else. `hold` is there only while exactly one hold on its machine
names the session by the very word: of one asked, the hold its node
began it in; of one that waits or failed, a hold another began it
in, so a reader that would begin it joins that hold and begins
nothing. Where more lines than one keep a session, `was` and the
rest are said by the line whose hold began last, and by the later
id where they began at once, so a row says the same wherever its
lines are read.
`why` is one line a person reads cold, with no id and no path in
it, at most 160 bytes, always there but for `asked`. `said` is the
node's own sentence as its log has it, one line of at most 480
bytes. Each has its controls escaped, so it is shown as it comes.
`begins` says who begins it again. `node`: its node asks its start
by itself at a look, having asked it already or asking it once its
turn comes or what holds it back passes, so whoever else would
begin it begins nothing. `hand`: no look of its node begins it, so
it comes back only where another begins it, and `cause` says why.
`fence`: it ran in a fence this machine's own launcher runs no
command in now, by what the machine declares as each judgement
reads it and by no refusal's words, so it is begun in that fence or
not at all, and no wait mends it. `refused`: its start was refused
for good in this boot. `begins-none`: its node was started to begin
no session after a boot. `kept-twice`: two lines its node keeps
each name it as theirs and neither took the other over, so they are
one session and one that took its name, and no look begins either
while both stand (A Held Session); a hold a hand begins it in is
named as `hold`, and the look that finds that hold lets both lines
go. It is read from the lines as each row is told, so it is said
from the node's first judgement, before any look. A node from before
this says `node` of such a row. Where more than one
holds, `fence` is said before `refused`, that before `begins-none`,
and that before `kept-twice`. One let go says
neither word, and one asked says `node` whatever the machine
declares since. `ran` is the fence it ran in as its line keeps it,
`none`, `fence` or `strict`, and `strict` where the line says none,
as its node would begin it: said wherever `begins` is. Where more
lines than one keep a session, it is the strictest any of them
says, since nothing tells which hold the session stood in. One that
begins a session a hand begins lays that fence on its start, or a
stricter one, and never a looser. A READER THAT READS NO `ran`
beside `hand`, or a word of it that it doesn't know, BEGINS NOTHING
BY ITSELF: it leaves the row to its node, or to a hand at the node.
All three are the session's own machine's words, for one that
brings sessions back on that machine, as a shell does. A node
answers `"Returns"` without them; an end of a link that hears one
beside a presence keeps none of them; and a row made of another
machine's presence says none, whatever that presence holds. So no
link carries them, and nothing begins a far session by a far
machine's word: a lent machine's node is whoever runs on it, and
`hand` kept on a row here would say «somebody else begin this» of
its session. A word of `begins` or `cause` that a reader doesn't
know is read as none.
It is read from the kept lines at the node's first judgement of its
sessions, so a session a boot ended never reads as only `ended` in
between; and each change of it is a change of that session's row to
one that watches, so a reader that waits on a return counts no
seconds. THE ORDER A READER SEES: `waits`; `asked`; `asked` with
`hold`; then, at the first look after the session's presence stands
in that hold, the line is taken away, and the row says no
`returning` and `held` the new hold. A session let go says `let-go`
for as long as its node runs, kept in that node's memory alone: a
node started again in the same boot says nothing of it, the row
then reads `ended` with no `returning`, and a reader that waited on
its return ends by what the row says then. It is the session's own
machine's node's word alone. Of another machine's session a row says
what a link wrote into its presence as `returningAs`, that machine's
node's word without `said`, `begins`, `cause` or `ran`, its `why`
one line of 160 bytes at the most; never what a presence says of
itself, and never of a presence
of this machine's. KNOWN WRONG: that holds only of a presence a link
wrote. A presence file laid in this machine's own folder that names
another machine was on no link, and is read as that machine's all
the same, `returningAs` and all: whoever can write that folder,
which is every session where node and sessions are one account, can
make such a row say a return no link said. The same stands of
`heldAs`, `startedByAs`, `joinedAs` and `heldBeforeAs`, and no cure
is owed for the five, as none is for `held` above: where only the
node may write that folder, as on a worker machine, each is a link's
word, and where node and sessions are one account each narrows what
is so and is never proof of it. An end that hears a `returning`
beside a
presence writes it so, and an end says it beside the presence of
each session a hold on its machine keeps (A Link, frame 4). A
session a boot ended that is not back has no presence for an end to
say it beside, so of one that `waits` or `failed` such a row
says no `returning`, and a reader asks that machine. A `returning`
heard is drawn and never weighed: no judge, no look for lost lanes
and no placement reads it. An end older than it says none, and one a
later build
says in a shape this end can't read is read as none.

A session a boot ended has a row for as long as its node keeps a
line of it, whether or not a presence of it is there. Where no
presence makes a row of the session, the node makes one of the
kept line itself: `state` `ended`, `machine` its own, the `address`
and the `quest` the line kept, `held` by nothing, no `title`, since
a line keeps none, a `presence` that says the hold whose line made
it and nothing else (`{"kept": OLD}`), `at` when the hold the boot
ended it in was found ended or else when it began, and `returning`
as above: `waits`, `asked` or `failed`, never `let-go`, whose line
is gone. SO A ROW MAY STAND WITH NO PRESENCE BEHIND IT. Where the
node keeps the presences itself, as on a worker machine, a session
writes no file: the node writes it from what the session says on its
connection and takes it away as that closes, so no end, clean or
killed, leaves one. Where the
sessions write their own, as on the person's machine, an ended
session's file outlasts it for as long as their harness leaves it,
and the row is the presence's until then. The row is set and told
as any row is, so one that watches hears it come, change and go: it
goes at the judgement that finds a presence making a row of that
session, which takes its place under the same id, or that finds
its line taken away or let go. The two looks that read a session's
`at` to tell whether it ran since it was begun again read no such
row, which is no presence's word. The look for lost lanes knows a
record under this machine's name that names this machine by a
presence that names no session, and such a record is no session
standing to it; the row names none either, so it says the hold its
line was kept of, and by that word the look reads it as this
machine's own session, as it reads a presence a boot left: a going
under its id from another machine is asked of no node and told to
nobody while the row stands. KNOWN: it is counted among its
machine's ended sessions wherever those are counted, as a presence
left behind is; and until a line keeps its session's title, a
window names such a session by its address.

A session says `"rehearsal": true` where it was started as a
rehearsal: a run of the true road that is no real work. The word is
its node's and never the session's. Of a session on this machine it
is said by the node's book of starts alone, of the hold its presence
names, read as its starter is: where that line says the start was a
rehearsal (a start's `rehearsal`, see `"Start"`), the row says so,
whatever the presence says under any name. Of a session on another
machine it is said only where the link that carried its presence
kept that machine's node's word of it (A Link); of a session heard
by its stub, only where the stub says that word beside the hold
that joins its session, as the machine that told it kept it.
It is left out of every other row, so a row an older node made says
none. What such a session puts to its person its harness marks: its
`wants` says `"rehearsal": true`. A want is left out of what a node
counts as needing the person only where both stand, the row's word
and the want's, and its session is counted as one that wants
nothing, in a team's `counts`, in a swarm's standing and in its
cell's `standing` (The Daemon Interface), so a rehearsal that waits
idle on such a want stands `quiet`. A fault of either word alone
shows the want, since a real ask hidden costs the person more than a
rehearsal's shown. The session is listed with its row's word
wherever sessions are listed, its `wants` is said whole on its row,
and the want is kept, written and answered as any want is. KNOWN: a
session started as a rehearsal by mistake has its marked asks
counted nowhere, and its row's `rehearsal` is what shows it; a hold
two sessions' presences name says the word of neither; and a cell's
record says what a rehearsal asks (`asks`) while it stands
`quiet`.

A session that stands in a hold says `held_before` where its own
machine's node keeps that it stood in other holds before: a list of
holds' ids and nothing else, newest first, at most eight, never the
hold it says as `held`, and no such field where there is none. A
window keeps the id of the hold it joined, a boot ends that hold,
and the session comes back in another; this is what leads the old
id to the new hold. THE ORDER A READER SEES for one hold OLD:
`returning` with `was` OLD, `waits` then `asked`; `asked` with
`hold` NEW; then no `returning`, `held` NEW and `held_before`
holding OLD, for as long as the row says a hold. What is kept is
one file a hold, `OLD.back`, `{"session", "when"}`, in the folder
the lines are kept in (A Held Session), written before the line of
OLD is taken away, at the two places a line goes while its session
may be here again: where its session stands in a newer hold,
whichever boot kept the line, and where the look lets go a line an
earlier boot left. So the list may hold a hold no boot ended: one
that ended while its session went on in another. A node ended
between the two leaves the line, and the next look does both again.
Where the file can't be written the log says once `the hold OLD
can't be kept as one SESSION stood in before: ERROR; a window that
kept its id is led nowhere by it`, the line goes all the same, and
no later look writes it. A file stays while a line there names its
session or a hold lying on the machine resumes it, through a node
started again and later boots. The minute's look takes away one
whose session has neither, one that doesn't read, and the oldest
past eight of one session, so that the ninth hold drops the first:
each only ten minutes or more after it was written. That look reads
the folder and the holds as they lie and never what the node
remembers of its sessions, so a node that has judged none yet takes
none away for it. A look reads at most 1024 such files and leaves
the rest as they lie, so past that many a row may say fewer holds
than are kept. The node reads the files at its first judgement
of its sessions, so a row says them from its first answer. WHAT IS
KEPT IS THE NODE'S OWN WORD, held to that where another account
could write there, as a worker machine's sessions run as another account
than its node. Nothing is kept from a line another account could have
written, and the log says once `the line kept of the hold OLD isn't
this node's account's alone to write, so it isn't kept as one
SESSION stood in before; a window that kept its id is led nowhere
by it`. A file is believed only where it and the folder it is
opened in are the node's account's own and neither a group nor any
other may write them; any other reads as one that doesn't read.
Where the node comes to keep OLD and a file there already names
another session, doesn't read or isn't its own, its word is laid
over that file and the log says once `what was kept of the hold OLD
named OTHER as the session that stood in it, and this node keeps
that SESSION stood in it: its own word is laid over it`, or, for `named
OTHER as the session that stood in it`, `read as nothing or wasn't
this node's alone to write`. Where the node and its sessions run as
one account, as on the person's own machine, none of this tells one
writer from another. Nothing
else that reads that folder takes a name ending `.back`: the lines'
read takes `ID.json` alone, the trees' sweep `ID.tree` alone, a
line laid aside is `ID.past`, a line's write goes by `.ID.new`, and
all else there goes by a hold's id; a build older
than this leaves the files lying. KNOWING AN OLD
ID GRANTS NOTHING: the row names a hold, as `held` and `returning`
already do, and a join of that hold meets the judge every join
meets. An end older than this reads the row and drops the field,
and a node older than this that passes a row on passes it without.
It is the session's own machine's node's word alone, as `returning`
is: of another machine's session a row says what a link wrote into
its presence as `heldBeforeAs`, only beside a `heldAs`, eight at the
most, each shaped as a hold's id and the hold it stands in never
among them; never what a presence says of itself. An end that hears
`held_before` beside a presence writes it so, and an end says it of
each session a hold on its machine keeps (A Link, frame 4). KNOWN
WRONG: a presence file laid in this
machine's own folder that names another machine is read as that
machine's though no link wrote it, so «never what a presence says of
itself» is untrue in that arm, as of `returning` above; a session a
host runs stands in no
hold, so what is kept of its old hold goes after the ten minutes; a
hold two sessions stand in is neither's own, and no line of it is
kept to say; a file written while a look reads the folder may
be missing from the row until the look after; and a session's id is
its own presence's word, so a session that says another's id from a
hold of its own, once that one's hold lies no more, is read as that
session come back: its line is taken away, and the node itself
keeps that the old hold held it, so the old id leads to the hold
that session stands in. Until this, an old id
led nowhere once its session was back.

A session of this machine's that a hold of its own keeps says `uses`
in the reply to `"Sessions"`, and nowhere else: what that hold's
scope uses, as the kernel counts it, as `{"at", "since", "cpu_usec",
"memory_bytes", "memory_peak_bytes", "read_bytes", "written_bytes",
"processes"}`. `at` is when the node read it, an RFC 3339 time by the
node's clock, and `since` when the hold began, as its record says.
The six counts are whole numbers: the processor time the scope used,
in microseconds; the memory it holds now and the most it held at
once, in bytes; the bytes it read from its disks and wrote to them;
and how many processes run in it. Each count runs from when the
scope began, which is `since`, so a rate is made of two readings and
the `at` of each, and a peak may be as old as `since`. A count the
kernel says none of, as a kernel from before that count or a scope
with no such controller does, is `null`, which is not nought. The
scope is the one a service manager runs a holder in,
`mycelium-pi-<id>.scope`: it is read as the last name of the control
group the kernel says the holder is in and taken only where it is
named for that hold's own id, below where the node's own list of
mounts says control groups are mounted, so nothing else's counts are
said as a session's. No key is not nought either. A session says no
`uses` where no hold keeps it; where its hold runs in no such scope,
as one started with no service manager does and every hold on a Mac;
where it runs in a pi host; and where it is on another machine. A
hold that joins or tends a hosted session runs in a scope too, but
that scope counts the joining program and not the session's own,
which its host runs beside every other session it holds, so none of
the host's counts is one session's to say. A session on another
machine is said by that machine's own node alone, asked there: no
link carries `uses` beside a presence, no watch is told it and no
record a node keeps bears it, since a figure that moves at each
reading would change every session's record each time it was read.
A node asks it of another machine for an asker at its own socket,
and only then (`UsesOn`, the daemon interface). Not counted: what a
session starts as a service of its own, which runs outside the
scope; and, in `processes` alone, those in a group below the scope,
which its processor time, its memory and its bytes do count. A
reading is kept five seconds, and a list asked inside them says that
reading again, `at` and all, so a hold's files are read at most once
in five seconds however often the sessions are asked. A node from
before this says none, a reader from before this drops the key, and
one that reads it in a shape it doesn't know reads none and keeps
the rest of the record.

Beside the scope's counts `uses` says `log_bytes`, the bytes its
session's own log file holds. It is absent from a node from before
the key. The log is the one plain file whose name ends `_<id>.jsonl`,
`<id>` the session's id, in the folder pi keeps its sessions in or in
the folder of that one named for where the session's presence says it
began (`cwd`). Where the machine's launchers run sessions as another
account than the node's own, both are looked for in that account's
home. `log_bytes` is that file's length, read with the scope and kept
as long, and `null` where no such file is found, several go by the
id, or what is named so is a link: it is never nought. A hidden file
is no log, and no other folder is looked in.

Beside them too `uses` says `trees`, what the session's work trees
hold on its machine's disk, as `{"at", "bytes", "whole"}`. A node
walks no tree: it reads the one file the machine's disk guard keeps
its counts in, 4 MiB of it at the most, and the records the sessions'
harness keeps of each tree its broker cut and the sessions holding
it. A session's trees are those a record names it a holder of,
which is the word of the account the sessions run as and holds no
session to anything: the figure is to be shown, and nothing decided by
it. Each tree is counted as the folder that is the tree or holds it,
the deepest such, among those a class of the guard's that declares the
part `trees` counts apart, each a folder straight in the class's one
root; a folder is counted once however many of the session's trees lie
in it. `bytes` is what the guard says those folders hold of their own,
summed: a tree two sessions hold, or a folder a tree of each lies in,
is in each one's, and where the guard counts apart what folders share,
what a tree shares with another folder is in none. `at` is when the
oldest count that holds one of them ended, which may be a day old or
more, and of a session no count holds a tree of, when the oldest count
of trees read ended. `whole` is `false` where `bytes` is a floor:
a count that holds one of them says it isn't whole, a tree is in
no count, as one cut since the count is, or the records name less
than is there, as where one wasn't read or names a tree that stands
and can't be made a work tree of. A session that holds no tree says
`bytes` 0, and a tree that is gone is no tree. `trees` is `null`,
which is not nought, where the machine's guard keeps no such file,
the file is past reading, no class it counts declares the part
`trees` or no reading is made yet; it is absent from a node from
before the key, and `null` where a later node passes that node's
answer on. A reading of the file and the records is made on a thread
of its own and kept a minute, and a list asked inside it says that
reading again. The list that finds none so young has the next made
and waits a quarter of a second for it at the most: one that takes
longer is said by a later list, and the last is said until then.

The kernel counts nothing of a scope's network, so `uses` says of it
what the machine's firewall counted, where the machine has it count:
`traffic`, as `{"since", "received", "sent", "received_here",
"sent_here"}`. The four counts are whole numbers of bytes, of IP
packets: what the scope's sockets received and sent on links that
leave the machine, and, apart, on links that never leave it, as
loopback is, where a session's model calls go to a relay on its own
machine. A kind the scope has none of is 0. They run from `since`,
an RFC 3339 time to the second, the scope's first packet the firewall
counted: that is the scope's own beginning where the firewall's table
stood before it, and later where the table was made afresh under it,
so a rate is made of the counts and their own `since`, never the
hold's. The machine writes every standing control group's counts to
one file each half minute (`/run/slice-tally/counters.json`, by the
group's path), and the node reads that file as it reads the scope's
own, when the reading is made, and keeps no count of its own. Where
it says no `traffic` it says `traffic_unsaid`, why, in one word, and
never a nought in a count's place: `uncounted`, the machine writes no
such file, as one whose firewall counts nothing; `unread`, the file,
or what it holds of this scope, is in no shape the node knows;
`stale`, the file was written over two minutes before the reading,
so its writer has stopped; `unseen`, the file holds no count of this
scope, which had sent and received nothing when the file was last
written. Not counted: a packet with no socket on the
machine, as one forwarded for a container is. A node from before this
says neither key, and a reader from before this drops both.

A
held session of this machine's has as its `window` the latest window
joined to its holder that is still joined, or none. A held session says
`joined` where its holder counts them: how many terminals are joined
to it now, a window of the person's on any machine that joined it
among them whether it said which window it is or not, as one joined
from another machine doesn't. While that is 0 it says
`unjoined_since` too, an RFC 3339 time: its holder's start, or when
the last terminal left; a holder started as one whose session never
had a terminal joined (`holder --never-joined`) says none until one
has joined and left, as its own start, later than the session's,
would read as when a last one left. A node starts a holder so in
three cases alone: its own fork, a session made as it starts; a
carry's arrival that the node relaying it says none ever joined,
kept as a start's `none_joined` below says; and a
session that ended on its machine and is brought back by its id
alone (`pi --session ID`), where how the hold it ended in ended
(`counted`) says none was ever joined. That is none joined and no
time, in a hold whose command last named that session; or none
joined since the very time that hold began, where the session's id
says it began within that hold's life and the hold's command named
it, or named no session and took none up, as `--continue` does
whichever was latest there. The hold is the one its presence names,
its seat where sessions have seats, and the time is its id's, which
says when a session began and never where: the node's own reading,
resting on those words. A hold that ended with a terminal joined or
after one left, one that kept no count or whose outcome is gone, as
after a week or a reboot, an id that tells no time beside a count
that has one, a session started by other words, one whose id begins
another's, one that ended on another machine, one whose presence
says a host runs it, one that another hold kept as ended names by
its command and that ended no earlier, unless that hold says none
ever joined it either, and a carry's arrival that says nothing of
its joins, or whose word isn't kept, are started as before,
so
such a session reads as having lost a window rather than as never
having had one: where the node
can't tell, it is listed. Its own machine's node reads both
from the
holder's record, and a link carries them with its presence (A Link,
above), so another machine's node says them of a session that
machine's own link told it with its hold, a minute or two behind
where nothing else of its presence moves. Neither is said of a
session no holder keeps, of a node from before the count, of a
holder from before it that no join has marked (the mark a join
keeps, under what a holder serves), of one told as a stub, or of one
on another machine that is
out of reach or ended and not parked, whose last count heard is not
the count now, though its presence as carried keeps that under
`joinedAs`, which is no word of now. One parked there, whose holder
stands, says both still. And a link says neither to an end it tells
as a worker is told: none is not known, never nobody there. The
count is of
connections that said a size, so a terminal whose way died unsaid
is counted until its machine's end of that way closes. Both are a
node's word of a count its holder keeps, to be drawn and never
weighed, but by a machine's look to ease itself, of a session its
own holder holds, as that look reads whether it is on the person's
screen (A Machine Easing Itself). A held session says
`attach` too, the words that join it from a terminal on this machine, to
be run as given: `mycelium` here, or the dial's words for a machine a
link of this node's reaches, and none while no link does. A machine
reached only by a link another process carries to this node, as the
end of a link that machine dialled does, is dialled by nothing here,
so the words of a hold there say `--joined-back` ahead of their `--`:
the join asks this node first to have its window joined back
(`JoinBack`, The Daemon Interface) and goes on by the words where
no window is joined back. A machine this node keeps a link to in its
own process is given no such word, nor is a session within a pi host.
No words are said
either where the session is held as what is no id a holder gives, 1
to 64 ASCII letters and digits and never `self`: the hold another
machine names is one word of the command run here, so one that
could read as an option of `attach` is given no command. The node's
log says which session is held so, with the word plain and cut, in
one whole line: `ADDRESS (session ID) on MACHINE is said to be held
as "WORD", which is no hold's id, so this node says no words that
join it`. A hold shaped as what a gate's or a lend's run is held
as, `gate-` or `lend-` and twelve digits of lower-case hex, is no
such id either and is given no command, but it is the shape a
lane's presence names, so no line is said of it, whether or not
this node asked that run. A line is
said once in each hour, an hour beginning at the first line said
once the last has ended; the hour is one run's of the node, kept in
no file, and of time that run's own clock counted. In that hour 8
lines
of one machine's sessions are said and then, once, that no more of
its are, and 64 lines are said whatever machines they name, the
last of them that no more are. They are the first the node comes to
in the hour, so the rest go unsaid, in the next hour too where it
comes to the same first. It comes to a session on another machine
each time it judges the sessions, and to one on its own machine
only as it reads that session anew, as when its presence or its
hold changes, under the same hour and bounds: so one it first reads
once the hour's lines are spent goes unsaid while its presence
stands. Over SSH, the words that join a session are
`mycelium --realm REALM attach --on MACHINE ID -- WORDS`,
`WORDS` being SSH's to that machine's own: run here, it runs `WORDS`
and runs them again each time SSH ends 255, as it does when its link
drops. SSH's words are given `-o ServerAliveInterval=5 -o
ServerAliveCountMax=3` after `ssh`, served so and added to words that
name neither, so a way that dies saying nothing, as a dock's address
does when it is undocked, ends within 15 seconds rather than never.
The join itself adds `-o ConnectTimeout=15` to SSH's words that name
no such bound, served or not: SSH's own bound on each address it
tries, the lookup of the name aside, and, where a program of the
person's SSH configuration makes the connection, on that program's
start and the far SSH's first word together. So a try begun while the
way is down ends as a dropped link does within seconds rather than
when the system gives up on the connection, and one slower than the
bound is tried again. A bound on the line outranks one the person's
SSH configuration names. Words that run anything but `ssh`, a
provider's program's among them, are given none of these: there the
program's own SSH words say how soon a dead way ends a try.
Each time it puts back the terminal modes the program there left set
(the kitty keyboard flags, the alternate screen, a hidden cursor, a
wrap at the last column turned off, colour and style, a character set
other than the plain one, mouse and focus reports and bracketed
paste) when its standard error
is a terminal, and waits 1
second, then twice as long each time up to 30, back to 1 after a join
that held 45 seconds, which is longer than a try that died connecting
at each of two addresses. As the try that follows the wait begins, and
not before, it says `Lost the link to MACHINE at HH:MM:SS.` and
beneath it `Trying again (try N). Ctrl+C closes this window.`: two
short rows on purpose, since as one row they are 113 columns with a
worker machine's name of 34 letters and wrapped in every window.
`HH:MM:SS` is when the join's SSH ended, by
this machine's clock, and stays as first said; `N` counts the tries
since, from 1; both begin anew at the drop that ends a join that held
45 seconds, or one that ended otherwise. On a terminal that says its
height the two rows are kept alone at the window's top. Before them
the join turns origin mode off, turns the left and right margins
off, puts the scroll margins back to the window's first and last rows
and puts colour and style back (`CSI ? 6 l`, `CSI ? 69 l`, `CSI r`,
`CSI m`), which a program whose link dropped may have left set. Where
the window is taller than it was at the try before, as it is at try
1, the join puts the cursor on the last row (row 9999, which a
terminal takes as its last) and writes as many new lines as the
window has rows, so what the window showed moves up whole and none of
it is erased; a window made taller, which a terminal may fill from
its scrollback, is so moved up again, though it was as tall before it
was made shorter, and so is one that said no height at the try
before. Then, at
every try, it clears the window from its first row down and says the
two rows there, each ended. What a try says, SSH or a program that
makes SSH's connection, why it failed among it, shows beneath them
through the wait that follows, until the next try begins and clears
it, as does what a session drew whose join dropped within the 45
seconds; SSH is given no `LogLevel`. Elsewhere, and on a terminal that
says no height, the two rows are said anew each try, a line each.
Inside a hold the height is the hold's, which is that of the terminal
that joined it or changed size last: a taller terminal joined to the
same hold has as many of its rows erased as it is taller by.
Before each try it asks this node's `Sessions`, and once they
list the session `ended` and not parked, it says `TITLE has ended.`
and exits 0; one they don't list, or a node that doesn't answer, is
tried again. The same answer says the words that join each session
from here (`attach`), which the node builds as it answers, by the way
it reaches the session's machine then. Where those of a session
joined by its hold are `attach --on MACHINE ID -- WORDS` for that
machine and that hold, with words after the `--` and with
`--joined-back` ahead of it or not, the try that
follows runs those `WORDS`, kept alive and bound in connecting as
above, and so does each try after it; where they are other than the
words it ran last it says `Joining by the node's words of now.` as
that try begins, beneath the two rows. So a window that stands
through its node's restart dials, from its next drop, by the provider
that node has now, where it ran the words it was first given for as
long as it stood. The words it has stand where the node doesn't
answer, lists no such session, says no words for it, as while no link
of its own reaches the machine, or says words that are no such join;
and a session joined by `--host` and `--session` keeps the words it
was given. So does one opened through a worker machine (`attach
--through`), whose way to that machine may stand where no link of this
node's own reaches the session's machine: the node says no words once
such a link goes, and a way swapped for them would be left reaching
nothing. Words taken of the node whose first names a program that can't
be started from this terminal, as one only the node's account finds,
start nothing: the join says `PROGRAM can't be started here (WHY),
so this join runs the words it ran last.`, runs those, and takes
the node's words again only once it says others.
And a join takes words only of what the system says runs as its own
account, judged of each connection the words come by, at each
taking, and not of the folder the socket is in: a path says nothing
of what is connected to there, and another account could else stand
a socket of its own and name a program run as this one. What answers
as another account, or as none the system says, is still read for
whether the session runs, and the join keeps its words and says
nothing of it. A move such an answerer says is refused aloud: `NAME
is said to have moved to MACHINE by what runs as account N and not
this one's (M), so this hold still joins WHERE.`, or `by what the
system says no account of` where it says none, and the hold joins
where it did. `attach <name>`, `attach --next` and `attach
--through`, which run first the words the node says, judge the same
before they ask anything: where what answers at the node's socket
runs as another account, each ends with it asked nothing, its
refusal saying `what answers there runs as account N and not this
one's (M), so it isn't asked`. So one run as root on a machine whose
node runs as an account of its own is refused, and is run as that
account instead. The cells such a join then reads come by a
connection of their own, which picks the session and none of the
words that are run. Whether a session still runs, how it ended and
the session a window waits for are read of any account's, so another
account that answers there can end a join and can run nothing.
It exits with any other code the join ends with, and 130
on Ctrl+C. With 3, which a join ends with whose pi host let the
conversation go back to plain pi, it exits at once whatever this
node lists, as a join of a host on this machine does: what runs in
the window next reads a release by that code alone, and a window
that stayed on such a join would keep the code from it until a key.
Where its input and its standard error are a
terminal it first puts the terminal modes back and says `The pi
host on MACHINE let the conversation go back to plain pi, so this
window isn't kept to join it again: its join ended with 3, which is
how the host says so.`,
having dropped what was typed and not yet read, which was meant for
the program joined and not for what runs in the window next, though
it drops nothing where that terminal controls it and another group
than its own is in the terminal's foreground: a terminal stops a
group behind it for such a drop, and a join put behind its terminal
was stopped so where it had ended, its line unsaid;
elsewhere it says nothing. A join that is its hold's own, where it
saw its session, has by then asked of a carry of it, as after every
code but 255 and 130 (below), and where one takes the session it
waits as said there and says no such line. Where none does, a line
typed while it asked, five seconds at most, is dropped with the
rest, though the program joined had ended and what runs next would
have read it.
This node's `Sessions` are not asked
then, and nothing but the code says the host did: any words that
end 3 for another reason close a window that Return would have
joined again.
But where its input and its standard error are a terminal
and the code is none of 0, 3 and 130, it first asks this node's
`Sessions` five times over 2 seconds, and where each time they list
the session, and not as `ended` and not parked, it stays: it puts
the terminal modes back, says `"TITLE" is still listed on MACHINE,
and its join ended with CODE.`, each quote and backslash of the
title behind a backslash, then `Return joins it again.` and
`Ctrl+C or Ctrl+D closes this window.`, a line each and neither
wider than 40 columns, so what the keys do reads whole in a window
however narrow and however long the names before them. Where an
answer doesn't list the session so, or none comes,
a join that named a hold by its id, and is no hold's own program
nor opened through a worker machine, asks `Sessions` once more, given 5
seconds, a key or Ctrl+C heard before the answer. It is led on
where that answer comes as this account's, as words are taken
above; lists no session on `MACHINE` in the hold named; and lists
one alone there that says that id among its `held_before`, is `held`
in a hold whose id a holder could have, and says `attach` words that
are a join of that hold on `MACHINE`, as above. It then has the
terminal read for a key no more, a key heard until then closing the
window still, puts the terminal modes back and says `Joining NEW on
MACHINE in place of OLD: "TITLE" stood in OLD before, and this
machine's node says it is held as NEW now.`, the title quoted as
above, or `NEW` so quoted where it has none. From then it is the
hold `NEW` it joins, asks of and tells its window of, and the try
that follows, begun at once and no key asked for, takes that row's
words as the node's words of now are taken above, saying so, the
words it ran last standing where they start nothing here. So a
window that kept the id of a hold from before its session's machine
booted joins the hold the session came back in: the join on that
machine runs as the account its way reaches, which that machine's
node leads nowhere. It is
led on no more than three times running with no try between that ran 45
seconds. Any other answer leads nowhere, and it exits with the code
as before. Each line
it says at a terminal starts with a carriage return, since a join
that was killed leaves the terminal going down at a new line and not
back, and with an erase to the end of the row, so nothing a join
left there reads as the window's. It runs `WORDS` again at Return,
or the words one of those answers said where it said some that a
try takes, as above, and says the same line; it
exits 130 at Ctrl+C, whether
the terminal hands it over as a signal or as a key and whatever the
join ended with, since closing the window is the person's own
choice and no failure of the join. Ctrl+C as a key is the one byte
3, or the key spelt out where the join left the terminal spelling
keys out, as `ESC [ 99 ; MODIFIERS u` or `ESC [ 27 ; MODIFIERS ; 99
~`, the modifiers saying Control held and none other of the six keys
they count, a lock on or not, and the key pressed and not let go. It
exits 130 too at Ctrl+D: the person pressed it, so it is their own
close as Ctrl+C is. Where the join left the terminal read by the
line that is the end of what is typed; where it left keys handed on
as typed, as a join that was killed does, it is the one byte 4, or
the key spelt out as Ctrl+C is with 100 for 99, so a window that
stays after its join was killed closes at Ctrl+D too. A join that is
its hold's own
program is sent no signal by its terminal, and a terminal an SSH
that ended put back took Ctrl+C as its signal's key and handed
nothing on: there the join has the terminal hand each key over as
it is typed, none echoed and none taken for a signal's, and puts it
back as it
was as the command began, what was typed and not read dropped, as
each try begins and as the command ends, by whichever end it
comes to itself: left
so, a Ctrl+C typed
between tries was kept for the next SSH and reached the far
session, and the far terminal began with the same modes; and a
holder starts a join that ended as a program that quit unasked
does again on the same terminal, in a process that set nothing
and so put nothing back. What the terminal had is read once, as
the command begins, and it is set from that to hand keys over as
typed: read as keys were first heard, after an SSH that died
putting nothing back, as one that is killed does, it was that
SSH's own modes that were kept and put back, and the words run
again started on a terminal that read no line. A join that set
nothing puts the terminal back all the same, as each try begins
and as the command ends, wherever it reads other than it did as
the command began, and drops nothing typed then: a program that
ends having put nothing back, as an SSH that is killed does, would
leave the try after it, after a drop or at Return, to begin on a
terminal that reads no line and echoes no key, which the SSH run
then hands on to the far session, and a join at its person's own
terminal would leave it so as the command ends.
Between the tries it stays as that program left it. A join whose
group is not the one in the foreground of the terminal that
controls it, as one started in the background of a shell, sets
nothing there that it did not set before: it would be stopped
for it. A put-back the
terminal refused as a try begins is made again as the next begins
or as the command ends; one it refused as the command ends is
made no more. A join ended by a signal it does not
take, or by a panic, puts nothing back itself. Where its hold
ends with it, as after a panic, the terminal ends too; where its
holder starts a program on that terminal again, as after a join
killed by `SIGUSR2`, a holder on Linux sets the terminal's modes
before that start, as below, so the join started next reads by
the line all the same.
It hears
keys from the
moment the join has ended, dropping what was typed before, so
Ctrl+C or Ctrl+D closes it in the 2 seconds before it says it stays
too; a
Return typed then joins nothing. It exits with the code the join
ended with once its terminal answers no more, unless the hang-up
signal a terminal sends as it goes ends it first, which then is what
its starter reads; a terminal the join left answering a read at
once, or with nothing where nothing is typed, is waited on for its
key, and one it left read by the character is set to answer each key
as it comes, whatever least count the join left it. While it stays
it asks `Sessions` again
every 2 seconds, hearing a key as it asks as between asks and before
an answer that comes with it, and it waits out no ask as it closes;
once they list the session `ended` and not parked
it says `TITLE has ended.` and exits with the code the join ended
with: a home node holds a worker machine's word that a session ended for
20 seconds before carrying it out ([A
Link](a-link.md#a-link)), so a session
that truly ended is still listed as its window comes to stay. For
that a join that ends with 0, as one does when its session's
program ends, stays nowhere. `Sessions` that no longer list it, or a
node that doesn't answer, close no window that stays, since a node
started again lists no session of another machine until its link
carries it; but the window then says, once, `This machine's node no
longer says whether "TITLE" runs on MACHINE; it may have ended.` and
the two lines of what the keys do after it, and says the first line
and those two again once `Sessions` list it again: a node lists another
machine's session until it carries out its end and then no more,
never as `ended`, so that is how an end there reads here. A
provider's program's words are served the same, `WORDS`
being `PROGRAM run PLACE --` and the join there, so a `run` that ends
255 is read as SSH's is, a way that dropped; served bare until then,
they ran once. Run as a holder's own program, as a session carried to
another machine leaves it in its hold here, it joins only while a
terminal is joined to that hold. It is so run where its holder named
it the hold (`MYCELIUM_HELD`, in the folder of `MYCELIUM_PARKED`) and
the hold's record names its parent as `holder` and says `joined`.
While the record says `joined` 0 it runs no `WORDS`, having said `No
window is open here, so this isn't joined on MACHINE until one is.`;
it hears of a window by the record alone, whose folder it watches
and never reads on a clock, then says `Joining it on MACHINE.` and
runs them. When `joined` falls to 0 as they run it writes its wake
(`MYCELIUM_WAKE`), hangs up its own process group, waits no more than
2 seconds for `WORDS` to end, and exits 75, as a parked program that
wakes itself does, so its holder starts it again at once and it waits
again. The hang-up ends `WORDS` and what they started in that group,
as a provider's program's own SSH: a holder's program leads a group
and no terminal, so its exit alone would signal nobody; what left
the group is not reached. Where no wake is named, or it can't be
written, the join stays. While it waits it keeps one `Watch` of this
node open, which is sent each change of every session the node lists.
Once that says the session `ended` and not parked it says `TITLE has
ended.` and exits 0. Once it lists the session no more, having listed
it, and has not listed it again for ten minutes, it asks the node's
daemon interface for its `carry` records, given 5 seconds. Where the
newest carry of that session, from whichever machine, stands
`ordered`, `carrying` or `arrived` and is to another machine than
`MACHINE` (one that came after and brought it back says none takes
it from `MACHINE`; one from another machine to a third, as of a
session carried on from where it went, takes it still), or the node
says no records in that time, as one that
refuses the ask does, it waits ten minutes more and asks again;
otherwise it says `TITLE is listed on MACHINE no more, so it is
taken to have ended.` and exits 0. A node
also lists no more a session that runs on while its machine's node
is replaced, until the session says its presence again, and one a
carry takes to another machine, until its trees have arrived and it
is taken up there, minutes on: ten minutes idle after a true end
cost nothing, and a hold ended under a session that runs is the one
way left to it gone. Once the node lists the id of the
session it last listed in the hold on another machine, not as
`ended` unless parked, and has listed none in the hold for 2 seconds
after it first did, the session has moved: a node keeps one record
of an id. Where it is listed as `held` there, and what follows the
first `attach` of the words the node says of it is `--on`, that
machine, that hold and words after a `--`, the join says `TITLE
moved to THERE.`, names those words its hold's next program
(`MYCELIUM_AGAIN`), their first replaced by the program it runs as
itself, writes its wake and exits 75. Its holder then runs them in
its place and the hold's record says them as its `command` from then
on, so a window opened after is joined there and the machine the
session left can be turned down. A node builds the
words it says of every session it lists in a hold. Only of one it
lists in none, a session in a pi host on its own machine, does it
say the session's own text, so none of those words are taken. The
hold's program stays the one it ran, and the words after the `--`,
which it runs to reach the machine, are the node's.
Where the node says no such words the join says once `TITLE moved to
THERE, and this machine's node says no words that join it there from
here.` and watches on; where the hold can't be named them it says
`This hold couldn't be pointed at THERE, so it still joins MACHINE:
WHY.` and watches no more; and where what said the move answers as
another account than the join's, or as none the system says, as
above, it says `TITLE is said to have moved to THERE by what runs as
account N and not this one's (M), so this hold still joins MACHINE.`
(`by what the system says no account of` where it says none) and
watches no more where words were said.

While `WORDS` run, a window on its hold, the join keeps a `Watch` of
this node open the same way, so a session a carry takes while a
window stands open is followed at once. Once the node lists the
session the join saw last on another machine, as above, the join
asks the node's `carry` records, given 5 seconds, `WORDS` running
on. Only where the newest carry of that session takes it from
`MACHINE`, as above, the carries lead it from `MACHINE` to the
machine it is listed on, as below, the watch and the ask of the
carries each answered as the join's own account, and the node said
words that join it there, the join names its hold
those words first, then hangs up its own process group and waits
for `WORDS` as it does when `joined` falls to 0, puts the terminal
back, says `TITLE moved to THERE.` and exits 75: its holder runs
those words in its place, and the window, still open, is joined
where the session went. A listing alone moves no window whose
`WORDS` run: a session's id is its own presence's word, so a session
on any linked machine that said the id of a quiet session would have
that session's window hung up and joined to the sayer's own hold.
Nor does a carry of the id alone: the carries lead
a session from `MACHINE` by what each says it is from and to and
by when it was ordered, read as a time, one that says none, or
none that reads as a time, counting as older than any, never by
how the node says each stands, which it judges from the listing
itself. The newest of the session's from `MACHINE` begins them,
whatever the older ones showed. Of the later ones from where the
last led, the oldest that itself led on takes the session on: one
that is to `MACHINE`, or that a later carry is from where it is
to. Where none of them led on, the one that is to the machine the
node lists the session on does: of two ordered from one machine
the session went by one, and the other reads as carrying for half
an hour, as one whose step failed does. Where none is to that
machine the newest does. And so again, and they lead to where the
last of those is to: nowhere where that is `MACHINE` again, where
none is from `MACHINE`, or where the one that begins them says no
machine it is to. One the session `refused` is left out, and a
later one that says no machine it is from or to is passed over.
So a carry ordered later from another machine than `MACHINE` that
a later carry shows the session went on or back from moves no
window unless the carries lead the session back there before it,
as one a session left there that says the id orders. The last
machine the carries say it left for another than `MACHINE` is not
so held: with no later carry from where it went, a carry ordered
later from that machine leads where the node lists the session at
its end, so a session left there that says the id, orders a carry of
it and is listed at that carry's end has the window follow. One
it orders back to `MACHINE` has the window stay, and a carry back
to `MACHINE` whose step failed reads as one that took the session
back, so the carries lead nowhere though one ordered again after
it took the session on. So a
carry between other machines that those don't lead to moves no
window, as one a session elsewhere ordered of an id it said; and no
window is moved at once to a machine the carries only led its
session through, where a session left behind could say the id. A
session listed there, as one whose carry on has yet to begin is,
is followed once `WORDS` have ended, as below. Nothing is said of
a move not followed, `WORDS`
owning the terminal, and the node is watched again 30 seconds on
and as many seconds more, none to 29, as the join's process number
sets, then after twice as long each time, ten minutes at the most:
a carry recorded later is followed then. A hold that can't be named
the words says so as above and is watched no more, `WORDS` running
on. What the watch says of a session that ended or is listed no
more ends nothing while `WORDS` run, which end by it themselves,
and the node is watched again the same way: a carry may have its
source say the session ended a moment before the node lists it
where it went. A watch that ended, the node or the watch gone, is
made again 30 seconds on and as many seconds more, none to 29, as
the join's process number sets, mixed as below.

Where `WORDS` end with 255, a window on its hold, the ask of the
node's sessions the join makes before it tries again is read for
the session it saw last. Where the node lists none running in the
hold joined and lists that session on another machine, as above,
the next try begins by asking the node's `carry` records once, given
5 seconds, after as many thirtieths of the join's first wait of a
second, none to 29, as its process number sets, mixed as below: the
tries of one machine's windows drop in one instant as it is turned
down, and so ask and dial across a second, two of them in one
instant only where their numbers mix alike. Where the newest carry
takes the session from `MACHINE` and the carries lead it to where
it is listed, answered as the join's own account, as above,
the join follows it then, as one that waits follows it: it says
`TITLE moved to THERE.`, names its hold those words, writes its wake
and exits 75. With no such carry on record it follows only once two
such asks in a row, each after a drop, found no session running in
the hold joined: a carry's record may be gone, or the node started
again since, but one listing read amiss moves no window. A move
that may not be followed is said why once, by the lines above, and
tried for no more until the node lists another.

The far program of a session a carry takes may end before this node
lists the session where it went, and a join whose `WORDS` ended well
then ended its hold and closed its window on a session that ran on.
Where `WORDS` end otherwise than with 255 or with 130, a join that
is its hold's own asks the node's daemon interface once for its
`carry` records, given 5 seconds, before it ends or stays as above.
Where the newest carry of the session it saw takes it from `MACHINE`,
as above, it puts the terminal back, says `TITLE is being carried
from MACHINE. This window follows it once this machine's node lists
it.` and `Ctrl+C or Ctrl+D closes this window.`, and watches the
node, its window open. It hears those keys from before it says so,
read as a window that stays reads them, the terminal handing each
over as it is typed, since a holder's program is sent no signal by
its terminal, and either ends it with 130; they are heard while the
node is asked, too. Once
the session is listed on another machine it is followed as a join
that waits follows it, above. Once the node says it `ended` and not
parked, the join says so as above and ends with the code `WORDS`
ended with. The wait has an end: the records are asked again 30
seconds on and as many seconds more as the join's process number
sets, then after twice as long each time, ten minutes at the most,
and last twenty minutes after the wait began and as many seconds
more as that number sets. Once they say no carry
takes the session, as of one that failed or came back, the join says
`No carry takes TITLE from MACHINE any more, so this window waits
for it no more.`; where at that last ask none is said to have
stopped taking it, `TITLE is still listed nowhere. This window still
follows it once this machine's node lists it.`; and where the
session is listed on another machine with words the join may not
follow, the line above of that. It then says
the line of the keys again and stays, joined nowhere, until one of
them closes it, ending with 130, or its last window goes, ending
with the code `WORDS` ended with: a window that closes itself
leaves nothing to say which session it was. One
that said the session is still listed nowhere watches the node on
as it stays, asking nothing more, and follows the session whenever
it is listed on another machine, since a carry may land later than
the wait stood; once the node says it `ended`
and not parked the join says so as above and ends, as while it
waited. A node
that says no records at an ask after the first is asked again as
above. As its last window goes while it still waits, the join is
handed back to its holder, to wait there as above, and its own
terminal's hang-up ends it with 129 throughout. A node that says no
records at the first ask, or a carry it has not heard of by then,
leaves the join ending as it did.

The id outlives the join, which ends each
time the last window on its hold goes: it is kept beside the hold's
record as `<id>.seat`, three words and a new line, the session's id,
the machine and the hold it was seen in (for a join by host and
conversation the conversation's id, the host not kept), written
whole under `.<id>.seat` first, and the join started in its place
reads it as it begins to wait, so a session a carry took while a window
was on the hold is followed once that window has closed: the
session the join knew as that window opened, or the one its watch
said last while `WORDS` ran: that one is followed while they run,
and is kept as that watch says it, where it is another than the one
the join went by (a node answers a watch and then lists its
sessions, so a window can open between the two on a join that knows
none).
One that can't be written then is kept by a try that begins after it
is seen, after the wait below, where one follows. A join that waits
on a carry, above,
writes one its watch says in the hold, another than the one it went
by, as it is said, too. The join ends with that wait, so no try of
it follows to write one that could not be written.
A join keeps it as a wait ends in a window opening, where the session
it saw is not the one kept already. A join that starts with a window
on its hold, as one a carry leaves in a hold the person's window is
on, never waited and so watched nothing, and one that waited may have
seen no session before its window opened: where a try begins with no
session known and none kept, the join watches the node (`Watch`)
until it lists a session in its hold, not as `ended` unless parked,
keeps that and lets the watch go, so a session listed only after the
window opened is learnt as it is listed, on no clock. It keeps the
last of those listed as the watch begins, or else the first said
after. No two such watches stand at once. One that ended with none
listed, the node or the watch gone, as each time the node is
replaced, is made again 30 seconds on and as many seconds more, none
to 29, as are left of the join's process number, mixed, divided by
30: the joins whose watches a node's going ended come back over half
a minute and not at once, each such watch asked no oftener than once
in 30 seconds while the node stays away. The number is mixed first
since joins opened in one go have numbers a like stride apart, which
can put plain remainders on a few instants; mixed, they fall as
chance would have them, some still sharing one. A node that serves
no watch is asked no more before the join's next try. A session
whose seat can't be written, one this watch listed, one the join saw
as it waited for a window or one the watch of its try before heard
while its words ran, is written again after the same wait and seconds
more, and so on while a window stays on the hold, of the id the join
has in hand: the node is asked nothing for it. What is still to write
one session is let go as the watch of a try, or of a wait on a
carry, hears another in the hold, before that one is written and
whether or not the write lands,
and where a try begins knowing another, which is then the one written:
left standing it wrote its older session over the one just kept, or
wrote it once the seat could be written while nothing wrote the newer
(our council 000153). Where the write of the one heard fails, it is
written again in that try only once the join has gone by another and
what the node says leaves it going by that one again: a session is
written each time what the node says leaves the join going by
another than it did. Until it
is written the join started next knows the session kept before it,
or none, as below. Nothing is said of a watch that ended or a seat
unwritten: what shows it is the window opened next joining the
machine its session has left. The watch is let
go where the join comes to wait for a window, when the watch it
waits by sees the same, and that watch reads what the node has
already said before the join looks whether a window opened: a
window that opens once the node's listing has come finds the session
seen, and one that opens before it finds a join that knows none,
which then watches as above or, where a session is kept already,
goes by that one until the watch its try makes says another, kept as
it is said. What is kept is read from a plain file
alone, its first 256 bytes, and only where it names the machine and
the hold the join joins now, so one kept before the hold was pointed
elsewhere is not read; words longer than that are not written. A
session so read goes by the hold's id until the node lists it with a
title, and nothing is kept of which machine was said to have no words
that join it, so that line is said again by each join started. The
holder takes the file away as it starts and as it ends, and an end
asked of a hold whose holder was killed takes both names away. A join
cut between its write and the rename, as one that ends while what
its node said is being kept, leaves `.<id>.seat`, which the holder
does not take away as it ends: an end asked of the hold does, and
the next session a join keeps there is written over it. A join
that kept nothing, as one whose window closed before the node listed
its session, or whose node serves no watch, leaves the join after it
to follow nothing that left the hold before it began. A session
that ended while no watch stood is never said to have left, and its
join waits until a window opens. A join ends, saying nothing, with
129 once its own terminal has hung up, as a hold's has once its
holder is gone, a holder killed outright ending nothing it started:
one that waits for a window; one whose words run, which it ends
first, with all they started in its group where it leads one as a
hold's program does, as an SSH ends for no terminal's hang-up and
would leave the far session joined; and one that waits to try again,
which tries no more. It is told by the terminal's hang-up alone and
reads nothing there. Off Linux it is not told, and waits or runs
on. The watch a waiting
join keeps,
once it ends, is asked again after 30 seconds, and a node that
answers that ask otherwise is asked no more. The holder
there counts each join as a terminal. A record that says no `joined`
of its own, whatever marks its joins left beside it, one not there
within 2 seconds or that can't be read, and a join that is no child
of the holder named, join as before. A session
that runs among others in one pi host, whose presence says `hosted`
(`host`, the host's own key, and `conversation`, the id that outlives
the host's restarts), says its `host` and `conversation` too, and is
`held` by no process of its own: its process is the host's, which
many share, so the host's holder is none of its own. It says `held`
only where a hold here joins it by its command or tends it (A
Session's Tender). A part of `hosted` it can't read is
left out, as is all of it where the presence names as its `machine`
the machine that reads it (A Link). Its `attach` is
`mycelium --realm REALM attach --host HOST
--session CONVERSATION`, or the dial's words for it elsewhere; on
this machine, where its presence says the words that view it
(`hosted.view`), its `attach` is those words in their place, the
session's own text and no word of the node's, which a launcher
opens a window with and `mycelium attach` never runs (A Held
Session). One on another machine is given no `attach` where its
host is none of this node's realm's, `REALM-attended` and
`REALM-background`, or its conversation is no plain word, 1 to 128
ASCII letters, digits, `-`, `_` and `.` led by a letter or a
digit: both are that machine's words and two of the command run
here, ahead of its `--`, so one that could read as an option of
`attach` is given no command, as a hold that is no id is given
none. The node's log says which session, in one whole line, the
word plain and cut: `ADDRESS (session ID) on MACHINE is said to be
in a pi host that isn't joined, "HOST" is no host of realm REALM,
which are REALM-attended and REALM-background, so this node says
no words that join it`, or `ADDRESS (session ID) on MACHINE is
said to be in its pi host HOST as "WORD", which is no
conversation's id, so this node says no words that join it`. Such
lines are said once in each hour and under the bounds of the lines
of holds, 8 of one machine's sessions and 64 whatever machines
they name, in an hour and a count of their own. `mycelium attach`
judges the same of a session on another machine before it reads
its node's `attach`, so the words a node from before this says for
any host and conversation aren't run, and it says
what that machine said, quoted, and blames no link. A session on
this machine is given its `attach` as it was: `mycelium attach`
joins it by its host and conversation, the host held to the
realm's, and never by those words. The node's words
join it through its host's socket in the login's runtime folder,
`pi-host/HOST.sock`, or the folder it moved from while only that has
one (The Socket); closing that terminal only leaves, and a frame of
a kind it doesn't know is passed over rather than ending the join. Its
`presence` goes along whole, as its session wrote it, for a reader that
shows more of it, such as the launcher; a session elsewhere's is as
its link last sent it (Presence), with its process taken out; and one
whose presence names as its `machine` the machine reading it goes
along empty, `{}` (A Link).
Whether a session lives is its `state`, never anything in its
presence.

A machine is what its node measures of it when asked, the facts work is
placed by: its `name`, `measured_at`,
`state` (`ready` for a node answering
for itself or a machine a link carries, `unreachable` for one no link
reaches now, as of when one last did, and in a node's `"Machines"`
answer for one no link has spoken of since that node began, whatever
its record says, or `stopped` for one its way in said is stopped on
purpose, as a cloud machine someone stopped, which work and carries
never go to, as for one out of reach, but which nothing reads as
lost; a reader too old to know `stopped` fails to read the answer,
and a later one reads a state it doesn't know, a word or any other
shape, as `unreachable`, and so as a machine lost until it is a
build that knows the state, saying so in its log: a process that runs
on once a state an hour, a program at each run),
`stopped` beside a `stopped` state (`since`, when it was first said
stopped, `said`, when its way in last said so, each in whole seconds
since the epoch, and `by`, its provider's own words; never said by the
machine itself but where it holds the node off for a while, which
the node says of one out of reach in the words that machine refused
it by, ending `(mycelium hold-off)`, and stops saying as the hold's
time comes (see Membership); nor cleared by a timer, but cleared once
a link to it
comes up or its way in says anything else of it, as turning this
machine away; a node reads it only where its own way in said so since
it began, and reads any other out of reach; a way in knows which
machine it stops by the name first said over it, which its node keeps
for itself past a restart and an update, so a machine still stopped
when its node starts again is said by name before any link to it
comes up), `os`, `system` (`linux` or
`macos`, `null` from a node too old to say it), `arch`, `model` (a
Mac's is its identifier, such as `Mac14,2`), `model_name`, its kind in
words (`MacBook Air`, absent from a node too old to say it), `cpu`
(`model`, `cores`, and `busy`, the share of its cores' time spent busy
across the last five seconds or more, 0 to 1, absent from a node too old
to count it, which on a Mac is one older than its other facts, and from
any node in its first five seconds or while its system won't say),
`memory`
and `disk` in bytes (the disk holding its
account's home), `disk_free`, how much of that disk its account may
still write, in bytes (absent from a node too old to say), `disk_band`,
how full that disk is as the machine's disk guard bands it (`healthy`,
`filling`, `nearly-full` or `critically-full`, from the guard's
`status.json` while its heartbeat is under two minutes old, and absent
otherwise; the guard's earlier `pressure`, `urgent` and `critical` are
read as those three, and a band a node doesn't know, or one said in
no text, is read as absent;
a disk the guard calls critically full is `nearly-full` where the
guard says all three of its `free` bytes above its `nix_floor` and
`exhausted` false, since the guard may band it so by forecast hours
before it fills, and `critically-full` otherwise, a guard saying less,
or a figure in another shape, being taken at its word; no other band
is changed), `work_disk`, the disk its node's data home is on, the
one it looks in, under `mycelium`, for a queue's record another
account keeps, whether it is told of a record elsewhere or not:
`size` and `free`, what its node's account may still write, in
bytes. It is said only where the system numbers that disk another
than the one holding its account's home, as on a worker machine,
whose node and worker share that data home; two volumes that share
one pool's room are numbered so too. It is absent, never `null` and
never a disk of no size, where one disk holds both, where either
can't be read, as while a disk mounted above the data home isn't
mounted, where the read of it isn't done within a second, and for
as long after as that read is out, so a disk that doesn't answer
holds each measure made of it at once that second and no measure
after them, and from a
node from before this, which also leaves it out of a record it
passes on, as a program from before this does.
So a reader that holds a machine to how full its work disk is takes
none said as not known, never as one disk, wherever it knows the
machine to have one. On a worker machine the worker's group may
write the folder that holds the data home's name, so the figure is
one that account can shape: a reader holds it as the machine's own
word of itself, and as nothing surer. A data home that is itself
where a disk mounts is read, while that disk isn't mounted, as the
disk beneath. It says nothing of where a session's tree lies, which
the node isn't told: a machine whose sessions work on a third disk
says nothing of that one. A reader takes a `work_disk` in another
shape, of no size, or with more free than its size, as none said,
and its log is told,
`stops_and_starts`, said only by a node that looks at what it would
stop or start, which today is one a hand gave the word `dry` and
which acts on nothing, and is to be one that holds its provider's
sign-in and has the stopping and starting of machines on: `looked`,
when it last looked, by its own clock; no node holds it against a
clock: which node acts is judged by whether it changed inside 180 s
as the judging node saw it, and of those it heard change, the first
by name acts, names held byte against byte, itself among them; while
it has met one it has not yet seen change, it acts on nothing, as
it does for 180 s from its own first look, when a link may not yet
have spoken of a machine that looks. It says `armed` beside it, a
yes from the look at which it acts by root's file and a no while it
only looks, and a node of an older build says none and may be armed:
a node that says it is armed stands down to none that says it only
looks and waits on none of them, and one that says it only looks
stands down to any it hears that doesn't say so, whatever their
names. An `armed` that is no yes or no is read as none said, and the
reader's log is told. A
machine that says it no more is judged no longer and stays met while
its record is held: said again as it was, it is one whose word has
stood since it was first met, and said again changed it is heard.
One whose record the judging node's store holds no longer stays met
so for 180 s from the last look that held it, and is then forgotten
and met anew at its return. A
node sees it only of a machine its own
link reaches, since a machine's record is written by the end of the
link with that machine and passed on by no third; so two such nodes
with no link between them both act. Beside `looked`, a node armed
to empty machines says `cordons`, the names of the machines it
means to empty, eight at the most and left out where there is
none. A node that hears it gives a machine named there the taint
`cordoned`, `prefer_not`, as it weighs the others of its realm,
only where that machine's own record says under `made_by` that the
sayer made it or names the sayer under `emptied_by` (below), a
link spoke of the sayer since the hearing node
began, and that node saw the sayer's `looked` change inside 180 s;
so the word of a node that looks no more lapses three minutes on.
It gives none to a machine that declares nothing, nor a second to
one it gives the mark already. A name that is no text, or could be
no machine's, is passed over, a reader takes eight, and a node
from before the key reads `looked` and passes the rest over.
Emptyings are judged apart from stops and starts. A node that a
file of root's tells to empty machines says `empties` beside `looked`,
armed or not: the names of the machines it asks to empty or is
emptying, eight at the most, a list of none where it asks nothing
now, and left out by a node no such file tells to. It is not
`cordons` said twice. A machine cordoned to be stopped where it
stands, one emptied that waits for its stop, and each one
cordoned while its node is not the one to empty are under
`cordons` and not here; a machine whose program runs on though
its cordon came off, and one a path that may be needed stayed on,
are here and may be under `cordons` no more. Of the nodes
it hears change that say `empties`, itself among them, the one to
empty is one whose machine's record says under `made_by` that a
machine made it before one whose record says none, names ordering
each kind byte against byte: a machine no machine made is the
person's own, and an emptying is run from a paid one while one is
heard. An armed node reads past each that says it only looks, one
that only looks stands down to any that doesn't say so, and a
node that doesn't say `empties` is never the one. It waits as it
does for a stop: it empties nothing for 180 s from its first
look, nor while it has met a node it has not yet seen change. A
node names a machine there from the look that cordons it to be
emptied until its program ended well with nothing that may be
needed left on the machine, and at a look where it stands down
while its program runs there still. An `empties` that is no list
is read as left out; a name in it that is no text, or could be no
machine's, is passed over, and a reader takes eight. One
that names no instant is
read as none said, whatever it cordons or empties, and the reader's
log is told,
`accelerators` (each a `kind`, `gpu` or
`npu`, and its `driver`; one of a kind a reader doesn't know is left
out of what it reads, and a word that is no list, or a list holding
one that names no `kind` or no `driver` in text, is read as
`null`), and `power`: `on_battery`, true only with a
battery of its own and nothing plugged in, and `charge`, its own
batteries' mean in percent, `null` for a machine with none. A fact that
can't be read is `null`, never a guess. On Linux a node reads its
power supplies and its accelerators' drivers once in half a minute
each, by the kernel's clock that goes on through sleep, and says
what it read last to each measure made between, so `power` and
`accelerators` may be half a minute old and the length of their
reading. Only a whole listing is kept: one that couldn't be made,
that had an entry, a card's driver or a file past reading, a
peripheral's own battery's aside, that held a supply saying no
kind, or that found no accelerator is said as it was found and
read again at the next measure. A file past reading says nothing
of its supply, so mains whose `online` can't be read count as not
plugged in for that one measure. Its
`booted` is when it booted
and what its network has carried since, as its kernel says them: `at`,
the second it booted, and `received` and `sent`, the bytes that came
and went since over each interface a default route of its leaves by,
summed, each interface once and the loopback never. The two counts
are absent together where it has no default route or its kernel
counts none of those interfaces, and `booted` itself on macOS, from a
node built before the word, and where a node hears a word in no shape
it knows. The kernel counts `at` back from its clock, so a clock set
moves it by as much and it is no name for a boot; a count is its
interface's own, so one made again since the boot begins at nought.
Its `agents_slice` is what the kernel counts of the control group
`agents.slice` under its account's manager, which every session its
node holds runs in a scope of: `at`, when it was read, which is when
the machine was measured; `cpu_usec`, the processor time the group
has used since it began, in microseconds; and `memory_bytes`, the
memory it uses now, the files it has read among them. Each count is
as the kernel says it, so a rate is made of two readings. It is
absent from a node from before the key; where the machine keeps no
such group, as on macOS and where its node runs under no account's
manager; where the group says either count as none; and where a node
hears a word in no shape it knows.
Its `disk_uses` is what holds the disk of its account's home, and
any other its disk guard counts, as that guard last counted them: a
node walks no disk, and reads at each measure the one file the
machine's guard keeps its counts in, 4 MiB of it at the most. `at`
is when the oldest count read ended, which may be a day old or more.
`parts` is each part by `name`, the one word of 1 to 32 lowercase
letters its class declares, with its `bytes`: the bytes only that
part's classes hold, summed over every disk counted. Last is `rest`:
what the counted classes that name no part hold, with what more than
one class holds, counted once. What a class holds that something
outside every class holds too is in no part, and nothing no class
counted is in one. A record holds 16 parts at the most, `rest`
among them: of a machine that declares more, the 15 that hold most
are said and the others are counted into `rest`, as is a part
declared under a name in another shape. `whole` is `false` where a
count was cut at its bound, so a part's bytes are at least that
many. It is absent from a node from before the key; from a machine
whose guard keeps no such count or whose file is past reading; where
no counted class declares a part; and where a node hears a word in
no shape it knows, with no part or more than 16, or with a part
under a name in another shape.
Its `node` is what its node of the realm itself takes of it, as that
node counts once a minute of its one process, its threads with it:
`since`, the second the node started; `seconds`, how many the rates
are counted over, ten minutes or up to half a minute over at the
most; `processor`, its share of one core over them in whole
thousandths, the part of one left off, so 0.197 is 19.7% of one and
a share said under the bar is under it; `read` and `written`, the
bytes a minute it read and wrote that reached storage; `read_calls`,
the read calls it made a minute, and `read_calls_bytes`, the bytes a
minute those calls gave back, as the kernel counts them, from
storage, the page cache, a socket or a pipe alike; `memory`, the
bytes resident for it as last read; `sent`, the bytes its links sent
in the last hour, or since it started where that is less, by the
tally each link keeps, and `received`, the bytes they took off their
links over the same time, by the same tallies; `disk`, the bytes its
state folder takes, sized as the node starts and once an hour;
`busy_sessions`, the most sessions on the machine whose presence
said busy at once over the seconds, so 0 is a node at rest; and
`bar`, the most the node may take over ten minutes whatever runs on
its machine, its `processor`, `read` and `written` as those are
said: 0.05, 10000000 and 1000000 for a node at rest, and for each
session of `busy_sessions` 0.01 more of a core and 250000 more
written, to 0.15 and 5000000 at the most, `read` raised by none. It
is a ruling of the crate's lead, and it rides here already raised so
that no reader keeps a copy or works it out: a reader holds each
figure to the bar as said, whether a session is busy or not. It is
raised by the most busy at once at any count of the seconds, where
the figures held to it are of the seconds whole. A node that read no
session's presence whole at any of those counts says no
`busy_sessions` and the bar at rest, which is under what its busy
sessions would have raised it to. So does a node built before the
bar was raised, whatever was busy: `busy_sessions` over 0 beside a
`processor` of 0.05 is such a node's word, since no raised bar says
it, and a reader that holds it to that bar holds it to less than is
ruled. The share of a core is the node's process's
alone; what it read and wrote, and its read calls, take in each
process the node started, from when that one ended and the node took
its ending, since its kernel counts them so. `sent` is a least: a
tally is read once a minute, so what a link sent in its last minute
is lost where another with the same machine began inside that
minute, and a link dialled by a machine the node keeps no record of
is not read. `received` is a least the same way. Both run behind: a
link keeps its tally each minute, later while an act of a share
holds it, and the node reads it at its own minute's count. A count
not read is absent, never 0: `received` while a link that was up in
its time counted none of what it took, as one whose end was built
before a link counted it does until that link is made again, such a
link taken as up where it began or sent anything since the count
before, or last stood within ten minutes; each rate while
`seconds` is under 60, so a node just started is judged by nobody,
`read`, `written`, the two of its calls and `memory` on macOS,
`busy_sessions` of a reading of presences that came up short, and
`disk` until it is first sized, where the folder can't be read, and
where it holds more than 2,000,000 entries. What a link another
machine dialled takes is its own process's and is in none of these
but `sent` and `received`. `node` itself
is absent from a measure for no realm,
from a node built before the word, once that node's newest count is
over 180 s from the clock that reads it, behind or ahead, and where
a node hears a word in no shape it knows, a `processor` that is no
share among them; a key in it that a reader doesn't know is passed
over. Counts made before a clock was set back move no rate.
Its `takes_hyph` is true where the reader its node's build reads a
record's id by (`is_quest` in `src/share/ledger.rs`) takes a
hypha's id under `HYPH` as it takes a quest's under `QEST`. The
node asks that reader itself, as it gathers what it measures from
at each measure, and no configuration sets it. It is absent where
the reader takes none, and from every measure that is not the
node's own: the end of a link that measures for a node that gives
it no answer says nothing of it, since the build it would answer
for is its own, which may be newer than its node's. Whoever would
write a machine an id under `HYPH`, or rename a record there to
one, reads it of that machine first, and of a machine in reach: a
machine that says nothing, or says any word but true, is read as
no, as a node built before the word is, and one out of reach says
what it said last, which may be another build's. A machine's record
put back as ready over a new link says none until its node says the
machine again. A yes is as old as that machine's last word of
itself, said each minute and later while an act of a share holds
its link, and vouches for its node's process alone:
the end of a link that stood before its node took a newer build is
a process of the older one, and reads an id as that build does
until the link is made again. A no may be a measure its node gave
no answer to in time, and is worth asking again a minute on.
Its `updated` is how its last
update to main ended, as its updater keeps it in
`/run/update-to-main/last.json` (`/var/run/update-to-main.last.json` on
macOS), and absent where none is kept,
as after a reboot. It carries `at`,
when the update ended: the updater's own where it says one, else when it
last wrote that file, to the second. Its `taken` is how the last signed
build it took ended, as its node keeps it in `taken.json` in its state
folder, and absent where it has taken none (`"Take"`, in The Socket).
Its `revision` is which build of mycelium its node runs, by what that
build says of itself in `share/mycelium/revision`: the time of the
commit it was built from, in whole seconds since 1970 began, which a
take holds a build against. It names a commit's time and no commit. A
node reads it once, as it starts, of the program it is, so a link
pointed at another build since changes nothing it says. Only a node
says it. A link's end that asks its node says on what the node
answers; where the node gives no answer, as while it restarts, the end
says what that node last said, for ten minutes and no longer. An end
built before the word reads past it and says the machine with none,
whatever its node runs. So it is absent where the node runs no build
of its store or one that says no revision, from a node too old to say,
and through an end too old to carry it. A reader takes 0 as none, and
believes a time more than a day after its own clock in nothing: no
take lets such a build in.

Its `built_from` is the commit of core its system was built from
and since when, where `revision` is the node's own build and may
be of another commit: `commit`, its forty letters whole, and `since`,
the second the switch that first brought that commit ran, in whole
seconds since 1970 began. Whatever measures the machine reads them
then, the commit from `/etc/mycelium/system.json` and the second from
`/var/lib/mycelium-system/since`, since a node outlives the switch
that brings a new system. `since` is absent where the second file
stands for no commit or another's, or counts a moment later than a
calendar holds; of a second file that stands and is not read as this
commit's moment the node's log is told. `built_from` itself is absent
where the system lays no commit, as one built from a tree with
changes no commit holds; where the file names no commit whole, holds
more than 4096 bytes or is a link that leads to no file, which the
node's log is told, each such line once an hour and eight of them an
hour at the most; from a node built before the word; and where a node
hears a word that names no commit whole. A `since` a node hears that
counts no seconds, or more than a calendar holds, is left out alone.
A reader takes its absence as not known, never as not running that
commit. A word a node hears and can't read at all, a
number past any it counts or one nested deeper than it reads, is
none said and costs the record nothing else where the record is
read from its text, as a link's frames and the socket's answers
are. Where a line is held whole before it is read, as the lines a
link's own process answers its node with are, such a word fails the
line before any field of it is asked, and no field's reader mends
that. A word that is an object keyed by
`$serde_json::private::RawValue`, the name one library keeps for a
word's own text, is read as the plain object it looks like under
either kind of reader, and costs no record. Under `updated` and
`taken`, which a record says again as they were said, a word that is
or holds such an object is read as none said, so it is passed on to
no reader. So is one whose lists and objects lie more than 64 deep
one inside another, whatever the innermost holds: each word is read
with a depth of its own. The bound is half of the 127 the library's
reader of text takes, so a record that says such a word again is
still read where it lies 63 deep in an answer.
`built_from` is the machine's own word of itself, read
from files a session with root there can write: a reader shows it as
what the machine says, and never takes it as proof of what it runs.

Its `starts_under` is the commit of core the build of the harness
that one link names was built from, and since when: `commit`,
its forty letters whole, and `since`, the second its harness's
profile was pointed at that build, in whole seconds since 1970
began. It is the word of that link, and of nothing that starts a
session: the next session on that machine starts under that build
where whatever starts it starts it on what the link names. A
launcher that asks more of a build than standing where the link
leads, and passes one it finds lacking over for another, starts its
sessions under that other, and this word names the link's build
still: a reader takes it as what the machine's link names, never as
proof of what a session there will start under. It says nothing of
what a session that runs there runs: a reader judging a
running session asks that session. Whatever measures the machine
reads them then of one link: the link its node was told its
sessions' harness stands at (`--harness-link`, or
`MYCELIUM_HARNESS_LINK` in its unit), and that link alone; or, told
of none or of one not named whole from the root, the profile
`node-harness` its takes of the harness move. Where the node is
silent and the end of its link to another machine measures the
machine itself, that end was told of no harness link and reads the
profile. The commit is read from
`share/agentic-harness/commit` in the build that link names where
that file stands, forty of 0-9 and a-f and no more than a line's
end after them, and otherwise from the last part of the link's own
target, its first hop, where it is such a forty; the second is the
link's own time, never its build's. The file is read through every
hop of the link, and only where its way ends at a file in the build
itself, as one look finds it: a plain folder of that way, or the
file itself, changed for a link or for another between the look
and the read is followed, and what it leads to is said only where
it holds such a forty alone. `since` is absent where the link's
time can't be read.
`starts_under` itself is absent where no link stands there, be it
that nothing does or that what does is no link; where the link
leads to nothing that stands, its build not laid yet or gone; where
the node can't look at the place; where its build names no commit
by its file or by its name; where
the file names no commit whole, or its way ends outside the build,
or at a link that leads nowhere, or it can't be read, which the
node's log is told as it is of the system's files, by eight lines
an hour that are its own; where the link or its build gives a
measure's reading no answer within a second, for that measure and
each after it until that reading ends, which the node's log is
told as it is of a work disk not read in time; where that reading
can't be begun or ends with no answer, of which the measure tells
no log; from a node built before the word; and where a node hears
a word that names no commit whole. A node told
a link says once as it starts which of four it found, where it
found one: nothing there, what is no link, a link that leads to
nothing, with its first hop as the link says it, in quotes and
escaped, or a place it can't look at. It says how the place stood
as it started, and no measure says any of the four, so one that
comes to be after is said by nothing. Where the place gives its
look no answer within a second, or the look ends with none, the
node says that and starts all the same, the look left to end by
itself. A link whose target can't be reached for any other reason
is said at the start as one that stands, and why it isn't read is
the measure's to say. A reader takes its absence as not known, and
never as a machine that starts no session: one with no such link
may start them all the same, under a build its launcher keeps. It
is the machine's own word of itself, as `built_from` is.
Where its node was told a link, it is the word of whoever may write
that link, any link on the way from it to the build's file, the
build, or a folder above one of them.

Its `lay` is how its holds follow the harness that link names, as
its node keeps it beside its holds (The Worker Socket): `state`,
one of `laid`, where no hold has gone first on that harness,
`waiting`, where one went and what became of it isn't known,
`followed`, where it came back, so every hold that asks is named
its start, and `stopped`, where it didn't, so every other session
there runs on the harness it had; `hold`, the hold that went first,
and `at`, when it went, as an RFC 3339 time, both absent while the
state is `laid`; and `why`, beside `stopped` alone, one word for
why it didn't come back: `ended`, where its hold ended before its
session was present again, `absent`, where its holder began a
program after the hold went and its session wasn't present from
it, or `unstarted`, where its holder couldn't start the program
named for it. `why` is
absent where the node has no word for the cause, and it is never
the node's sentence, which stays in that machine's log. The node
reads it at each measure and keeps and judges nothing by it: a
link that names another harness than the one kept as laid says
`laid`, before any hold has asked, so a lay that stopped is said
lifted as soon as a harness is laid anew, and it is said
`followed` only where the node kept that the first came back.
`lay` is absent from a node whose sessions run as its own account,
which keeps nothing of a lay; where the link names no harness; from
a machine only measured; from a node from before the key; and where
a node hears a word in no shape it knows, a state or a cause it has
no word for among them. It is the machine's own word of itself.

Its `unlike` is what its node of the realm refused sessions because
they run on a worker machine, that a session on a machine made for
the person is given, counted as each was refused: `day`, the UTC day
counted, as `2026-12-16`; `since`, the second that day's first was
counted, absent of a day with none; `bar`, how many of one kind in a day
is a strain, 3; `kinds`, each kind refused that day under its name,
absent where none was; and `before`, the `day` and `kinds` of the day
before, absent where no count was kept then. It counts too each take of
a harness or of pi that the machine's own unit refused its node, as
`take:harness` and `take:pi`. A kind's name says where it is
refused and what, as `link:start`, `lend:model` or
`socket:say-to-machine`: lower-case letters, digits and `:._-`, 64
bytes at the most, and the list of them is the build's own
(`src/unlike/kinds.rs`). Each kind says
`count`, how often; `first` and `last`, the seconds since 1970 began
of the day's first and last; `about`, up to 8 plain words of what the
refused act is of; and `by`, the address of the session last refused,
where it was known: letters and digits alone, 64 at the most, a name
and never a word of what the session said. Whatever measures the
machine for itself reads the count then from the realm's file in
mycelium's own state folder, `work.unlike.json` for the realm `work`:
the nodes of a machine's realms share that folder and each keeps its
own count. The node's worker socket, its lend and the end of a link
that hears a worker add to the file as they refuse, and the node as
its machine's unit refuses it a take, so no clock keeps
it. A machine that counts and refused nothing says `day` and `bar`
alone. As a node answers what the realm's machines are, its own
machine's `unlike` says too, under `left`, what each machine that has
left last counted, by that machine's name: `at`, the second it left
or, where its record says no leaving, the second it was last
measured; and its `day`, `kinds` and `before` as they read on the day
of the answer, each of the last two absent where empty. A machine is
said there while it counted anything that day or the day before, 64
machines at the most, those that left last. It is read as the node
answers from the records it keeps, so it is what each machine's link
last carried, and no link carries it onward. A refusal whose count
can't be written within 20 tries of the
file's lock, a millisecond apart, is refused all the same and left
out, so the count is a floor. The refusal that makes a kind's count of
the day 3 is said in the log, once that day: `mycelium: NAME was
refused 3 times this UTC day on this machine, the bar at which a
refusal counts as a pain of the machine`, with the kind's name, in
words that stay as they are for whatever follows the log. `unlike` is
absent from a node built before the word, from a measure that stands in
for another machine, where mycelium's folder doesn't stand, and where a
node hears a count in a shape it doesn't know, under a name no kind
is counted by, or of more than 64 kinds. A reader takes its absence
as not counted, never as none refused.

Its `unplaced` is the runs it holds for placing on other machines:
those it has sent to no door yet that a machine more would take, as
its placer counts them, so no machine's queue shows them. `said_at`
is when the placer said it; `runs`, how many; `cores`, their cores,
each run as the placer counts it at a door, summed; and
`longest_seconds`, how long the one that has waited longest has
waited. The node reads them each time it measures its machine, from
`unplaced.json` in mycelium's folder of its data home, beside the record
a door keeps there: one JSON object that says `"v": 1`, `at`, the
second the placer laid it, counted from 1970, `runs`, `cores` and
`longestSeconds`, each a whole number, with any other key passed
over. A placer that holds none lays it with `runs` 0. Its
`machines_short` is how many machines more that machine's own count
says its runs need than it lists to place on, the file's `need` less
its `listed` where it says both as whole numbers, nought where it
lists enough; a reader may only lower what it says of machines more
by it, never raise, and it is left out where the file says neither
figure, or either in another way. A node that stops and starts
the machines that cost money believes it only of a machine a file
of root's on its own machine names a placer's: of another it
believes nought, and reads any other count as not said. The whole
word is the
worker account's word and no measure of the node's, so a reader
weighs it as a session's, as it does a queue's record another account
keeps: no node places, starts or opens anything by it. It is said for
whatever weighs whether the machines that cost money carry their
work, and what that may do by it is bounded by the holds of the
balance's watch: a verdict held over 8 of its last 10 readings, 20
quiet minutes of one machine before it is stopped, and 10 minutes
between two starts. A file laid more than 60 minutes behind the
node's clock, or more than 2 minutes ahead of it, says nothing, so a
placer that stopped holds no machine up by the file it left; a reader
takes a `said_at` more than 10 minutes behind its own reading as
stale: it counts none of its runs, and says no machine can go while
it stands so. `unplaced` is absent from a machine
with no such file, from a node built before the word, from a measure
that looks for no queue's record, where the file is no plain file of
64 KiB or less in that shape, the node's log told why once for each
reason in an hour and never what it holds, and where a node hears a
word in no shape it knows or one whose `said_at` is no instant. A
reader takes its absence as not said, never as none waiting.

Its `runs_listed` is the machines its placer lists to place runs
on: `machines`, each by its name, in the order said; and
`lets_go`, the one of them the placer lets go, left out where it
lets none go. The node reads them each time it measures its
machine, from the file `runs-listed.json` in the folder of the
queue's record (`--queue-record`): one JSON object that says `at`,
the second the placer said it, counted from 1970, as a whole
number, `machines` as a list of names and, where one is let go,
`lets_go`, a name of that list, with any other key passed over. A
placer that lists none lays it with an empty list. The file's
second is read to judge the file by and isn't said: a placer lays
the file each minute, and the same list laid afresh is the same
word, so a machine's record moves by its list only when the list
does. The whole word is the worker account's word and no measure
of the node's, so a reader weighs it as a session's: no node stops
or starts a machine by its being said. It is said for a node that
stops the machines that cost money, which reads the balance past
each machine a list names and doesn't let go, so a machine a
placer counts on is never the one it stops. That node takes a
list only from a machine a file of root's on its own machine
names a placer's, of that list only as many names as the file
lets and only the names of machines it holds, and only while a
link reaches the placer's machine as it looks, so the word
can keep a machine up for as long as its placer's machine says it
and no longer, and can have none stopped that the node wouldn't
have stopped unlisted. A file laid more than 5 minutes behind the
node's clock, or more than 2 minutes ahead of it, says nothing,
so a placer that stopped holds no machine up and lets none go by
the file it left. `runs_listed` is absent from a machine with no
such file, from a node from before the word and from a node told
of no queue's record. It is absent too where the file is no plain
file of 64 KiB or less in that shape, names more than 256
machines or what could be no machine, or lets go a machine it
doesn't list; the node's log says why, once for each reason in an
hour, and never what the file holds. And it is absent where a
node hears the word in no shape it knows. A reader takes its
absence as not said, never as none listed.

Its `waited` is the runs its node turned away for want of cores or
memory that wait still. A node counts a run asked of it by a client
of its own, never one a link handed it, and naming no machine, since
one that names its machine waits for that one alone, which a
machine more wouldn't mend; and of those each that it sent nowhere
either in words that open by saying the cores it needs are taken now or
the memory it needs is held now, which `mycelium run` reads to end 75,
or needing another machine than one, as that command asks anew a run
a machine's queue turned away. `runs` is how many wait; `cores`, the
cores they named, summed, a run that names none adding none;
`since`, the second the one that has waited longest was first turned
away, counted from 1970 by the node's clock; and `for_memory`, how
many of them were turned away for memory and not for cores, left out
where none. A wait is one asker's run, known by the sessions that
claim its asker, its command and its folder. Asked again within 90
seconds of when it was last turned away it is the same wait and
keeps its second; placed, it is said no more, and waits on where a
queue turns it away within those 90 seconds; asked no more, it is
said for those 90 seconds and then let go. A node keeps 256 waits at
the most, in its memory alone, and lets go of the one turned away
longest ago for one more. So the count is a floor: a node that
starts again says none until it turns a run away again; a run that
ended 75 because no node answered is counted by none; and a run
another machine's node refused, after this node placed it there, is
counted only once its asker asks again and is sent nowhere. It is
said for whatever weighs whether the machines that cost money carry
their work, which sums it over the machines it counts whose facts
are fresh and decides nothing by it: no node places, starts or opens
anything by it. `waited` is absent from a machine whose node says
no run waits, from a node built before the word, from a measure any
other program makes, and where a node hears a word in no shape it
knows or one that counts no run. A reader can't tell a node that
turned none away from one that says no such word, so it takes the
absence as nothing said.

Its `health` is how the machine stands as its own health daemon says it,
where its node is given that daemon's socket (`--health-socket`): the
whole machine's word, `health`, and `parts`, each part's word by its
name. A word is `good`, `watch`, `bad` or `unread`, and any other, a
node's own or one a link carries, is read as `unread`. A part's name is
at most 32 of `a` to `z`, `0` to `9` and `-`, and there are at most 16
parts; any other part is left out. The node asks the daemon in the
daemon interface, `hello`, then a `watch` of kind `summary` and one of
kind `part`, and keeps from each record only its `health`, and a part's
`part`: never what a part says, nor when it was read, so the health
moves only when a word does, and holds under a kilobyte. A key the
daemon lets go (`summary`, or `part:NAME`) is let go too. The health is
absent, not `null`, while no daemon is given or answers, before one has
said the whole, and from a node too old to say, and absent reads as
unknown. A health a link carries in no shape of one is read as
absent. A daemon that goes away having said the whole is asked again
after two seconds, and one that never said it after twice as long each
time, up to a minute. A line past 64 KiB ends the watch, as a daemon
going away does. A word moving is said at once: the node keeps it in
its last measure, and each link says its machine again, a link another
machine dialled hearing it over a `Health` connection to its node.

Its `kit` is its realm's kit as its node was given it (`--kit`): a
folder whose `bin` holds the tools every machine in the realm is to
have, such as a Nix profile built for the realm, which each session and
run the node starts finds first on its path. It carries `path`, where
the folder is with any link to it resolved, which names its version
where it is in the Nix store, and `tools`, the name of each entry in
its `bin`, leaving out any beginning with a dot, in an order nothing
should lean on. Where the node refuses the kit it carries `refused`,
why, with `path` the folder as it was given and `tools` empty, so a
node too old to read why still finds no tool there. It carries `made`
where the kit says when it was made: the first line of the file `made`
at its root, digits alone counting the seconds since 1970 began and
more than none, as whoever built the kit laid it there; a first line
longer than 64 bytes says nothing, so no more than 65 bytes are read,
and a kit with no such file or line carries none. A `made` heard that
is no such count reads as none. It is absent where
the node is given no kit or is too old to say, and absent reads as
unknown. Both the node a machine dialled and the links it keeps say it.

Its `holds` is how many sessions its node holds running, parked ones
aside, whether or not each says it is a session, as a worker's fenced
pi, with no mesh, doesn't. Its node and its links say it each time they
say the machine. A machine's most (`sessions_at_most`, or what its offer
promised) is weighed against the larger of `holds` and the live
sessions known there, rather than their sum, since a held session that
says it is one is in both. It is absent from a node too old to say,
which counts only the sessions known.

Its `beside` is what it runs for the worker machines beside it, each a
run one beside asked of it, as its node counts them: `going`, how many
go on it now for each that asked, one with none left out and `going`
itself left out where none goes, and `ran`, how many it has taken since
its node started, each counted as it began, so one it refused is left
out whenever it was refused. It is the machine's own word of itself, the
machines in it named as its links' ends said them, and nothing is placed
or refused by it: it is said so that a person's view of the machines
shows where a run a full machine turned away went, and that view says it
only of a machine a link reaches now, since one out of reach or stopped
keeps what it last said; one put back in reach over a new link says none
of it until its node says the machine again. A machine that reads it of
another bounds it: a worker machine with none going, one not named as a
machine is (letters, digits, `-`, `_` and `@`, 64 bytes at most)
and any past sixteen are left out, and one that doesn't read
is taken as absent, never as a frame that can't be read. It is
absent where the machine has taken none since its node started,
from a node too old to say, and for the minute a link's end measured
the machine by itself because its node didn't answer in time, and
the three read alike.

Its `heard_this_run` is `true`, in a node's answer to `"Machines"`
alone, where a link was let in with the machine, or stood linked with
it, since that node began, a link it keeps or one the machine dialled;
it is absent otherwise, and from a node too old to say, and nothing
the machine or its record says sets it. The marks it is read from lie
in the node's state folder, where a session on the node's own machine
could write one, so it keeps out a stale record, not a session set on
faking a link.

Its `arrives_as_declared` is `true` where its node could start a
carried session's arrival, relayed over a link its key proved, in the
fence the arrival declares: a machine a person works at that keeps
none as having made it, where the link's end relays it as the
person's, and one where no person works, or that keeps which machine
made it, that keeps a proven relay's fence (see The Socket), whose
kernel can prove a link's end and whose record of the fences its
sessions were seen in can be read. It is
absent where the node would start every
arrival strict, and from a node too old to say. It says what the node
could do, not what it will: an arrival is still started strict where
it declares no fence on a machine no person works at, and raised
where its session ran stricter there, so a node carrying a session
judges the fence it would start in as well.

Its `attended` is `true` where a person works at it and `false`
where none does, as its node was started (`--unattended`, see The
Socket): the node alone knows it, and nothing else a machine says
tells it, not what it costs, when it leaves or who lent it. It is
absent from a machine only measured and from a node too old to say,
and absent reads as untold, never as either; so does `null`, and a
word that is neither `true` nor `false`, which costs a record only
the word. A link's end that measures alone, as while its node
restarts, says the machine without it, so it goes untold until the
node next answers. A record that read out of reach and is put back
as ready when a new link is let in says neither it nor
`arrives_as_declared` until its node says the machine again,
however long that node stays silent: what was said before the link
dropped may be another run's. A carry there is judged meanwhile as
to a node too old to say either, so one of a session that didn't run
strictly fenced is refused where the strict fence there holds no
agent's session. Where the record had said either word and its node
has said neither by the link's first keep, a minute on, the node
logs it once, as `tern is back in reach: who works there, whether
it keeps the fence an arrival declares and whether its build reads
a hypha's id go unsaid until its node says its machine again`, the
last since the record is put back saying no yes of a hypha's id
either; a link that ends within that minute,
left or dropped by its node, logs it as it ends, since no later
link finds a word dropped, whether or not the far node had the time
to answer. A process killed outright within that minute loses the
line, and so does a link another machine dialled whose way went
before it ended, since its log crosses that way. The record is put
back only once a dialled link's wait for its node to take its asks
is over, so a link dropped while it waits has dropped no word. A
link made again with a node that answers as it opens and
stands logs nothing of it; one whose node is slow to answer then,
as while it restarts, may be logged a moment before its words
cross.
What `attended` says tells a node carrying a session there
whose the arrival is judged to be: the person's where one works, and an
agent's where none does. It says how the node was started, not what
it will make of an arrival: a node a person works at still refuses
a carry whose link's end it judges an agent's (see The Socket). It
doesn't change while the node runs, says nothing of whether anyone
is at the keyboard, and is unrelated to the `attended` host a session
is moved to. A worker's is its own word, as all it says of itself
is, and it is said to every end that takes facts, a worker's too.

Its `emptied_by` names the machine whose node it takes as the one
that empties it, said by its own node alone and absent while it
takes none, from a machine only measured and from a node from
before the key. A node asks by naming the machine under `empties`
of its `stops_and_starts` (above), and the machine's node takes one that
says there that it is armed, that a link spoke of since the node
began, and that is the machine it reads as its maker or one whose
record says under `made_by` that the same maker made it and that
a file of root's on this machine names; a machine that reads no
maker takes none and reads no file. The file is
`/etc/mycelium/emptied-by`: the line `emptied-by`, then a
machine's name a line, eight at the most, the last line ended or
not. It is taken only where root owns it and its folder and no
other may write either, never through a link, and never by a node
that runs as root; where there is no file none is named, and one
that reads any other way is taken for none of its names. It is
read with each
reading below, so laying it, changing it or taking it away holds
from the next, and the node's log says which machines it names,
or why it isn't taken, at the first reading and as that changes.
It keeps the one it took while
that one names it still and its `looked` was seen to change
inside 180 s. Otherwise it takes none while a node that asks is
met and not yet seen to change, and then the first it hears: one
whose record says a machine made it before one whose record says
none, names ordering each kind. It reads this anew once in 10 s
at the most and keeps it in memory alone, so a node started again
takes none until it has seen an asker's word change. Three things
go by it. A node begins to move the machine's sessions only at a
look where the machine's record, measured inside 90 s, names that
node. No node stops a machine whose record names another. And the
machine's node refuses a `"CarryAsked"` from any machine but the
one named, one said with `withdrawn` aside. The name grants one
thing: a program on the machine named has its carry of this
machine's sessions taken (`"CarryAsked"`, below), which is why
root on the machine itself says whom it may name. A node so
named that will not empty the machine keeps it up and moves
nothing. A record put back as ready over a new link names none
until its node says it again. A word that could be no machine's
name reads as absent and costs a record only the word.

Its `carried_unwhole` is a count: how many sessions it carried off
that no settling says whole elsewhere, said by its own node alone.
The node counts the newest carry of each session that it ordered
from this machine, where that session left: it is seen running on
the machine the carry named, or it wrote its done file here since
the carry was ordered and is seen neither here nor refusing. Such
a carry is unwhole where the newest line the node kept of it
(`carried-whole.jsonl`, Carrying a Quest) says other than
`"whole": true`, and where the node keeps neither such a line nor
an answer of its settling. A carry answered before the oldest such
line the node holds was kept, with no line of its own, was settled
by a node from before this word and isn't counted. A carry counted
is written down (`left-unwhole.jsonl`, Carrying a Quest) and stays
counted, however old, until a settling of it says whole or a newer
carry of its session is kept. One whose session came back is
marked `back_at` in its line and is out of the count, whether or
not the session ends on this machine after that, until the
session is seen running on another machine. What says it came
back is this machine's own record of the sessions on it, never
another node's word of where one runs. A carry whose line the
node reads among its carries is judged back as any carry is: its
session runs here, with its done file written here since the
carry was ordered. A carry marked back whose session ends on
another machine,
with no count having seen it run there, stays out of the count.
The settle its session's machine asks reaches a carry of any age.
The node writes down 256 carries at the most. Where it holds as
many, a carry marked back gives way to one found left, the one
marked longest ago first, and nothing knows of it after; with none
marked, one past them is counted only for the seven days the node
reads its carries for, so the count is the least there are. A
carry ordered more than seven days ago that
no count wrote down, as one a node from before that file carried,
is not counted, so a count of 0 says nothing of it. The count is
made anew whenever what it is made from moves: a carry ordered, a
settling kept, a session seen to leave or come back. `whole` is
`pi-carry`'s word, made from files a session's own command can
write, so a session can make its own carry read whole and no
other's. It is absent from a machine only measured, from a node
from before the key, from one that settles no carries and from one
that can't read its carries or those lines: absent is no count of
none, and no node writes 0 for it. A word that is no count from 0 to
4294967295 reads as absent and costs a record only the word.
Nothing acts on it: it stops and holds no machine.

Its `made_by` names the machine that made it, as its node reads that
for itself: from the record laid as the machine was made, on a
machine that declares itself a worker. It is a machine's word of its
machine, a name, and shares only its spelling with a start's
`made_by`, which says who asked for a cell (see `"Start"`). It is
absent where the node
shares nothing, keeps no such record, can't read it or what the
machine declares, or kept the record on the first word of an end
that said it made the machine, so a machine that said that first
word is told to no other as a maker; and from a machine only
measured and a node too old to say. A word that is no machine's
name, as a hostname is and at most 255 bytes, reads as absent and
costs a record only the word. A record put back as ready when a new
link is let in says none until its node says the machine again, as
with `attended`, and a link's end that measures alone, as while its
node restarts or is slow to answer, says the machine without it, so
the record loses the word until the node next answers: a lane asked
meanwhile is refused as of a node that says none, and asking again
once the node has answered is the cure. A link's end older than the
word says and keeps a machine without it, so between two machines it
stands only where the end that says it and the end that keeps it
both run a build that has it. It is the machine's own word and tells
one thing
alone: a worker that says the maker a node reads as its own is a
worker machine beside that node (see `"Sprout"`). It is no reason to
believe anything else of the machine, and nothing of a person's goes by
it.

Its `here_mark` says whether the person is at it or away, as its
desktop marks it: `{"mark", "written"}`, the `mark` one of `here`
and `away`, the one word held by a file the node is told of as it
starts (`mycelium node --here-mark FILE`), and `written` when that
file was last written, in milliseconds since 1970. Only a node says
it, in its answer to `"Machine"`, and so to each of its links' ends
that takes facts, each time the end says the machine, a minute
apart while the link stands. A node watches the file, and a change
of its word is said at once by the end of each link the node keeps
in its own process, no oftener than once a second (RETRIES.md,
section 11), and by the end of each link another machine dialled
that said `machine_moved` as it connected to its node (`"Carry"`),
to which the node writes a line; the end of a link from before that
word says it at its next keep. The file
is read each time, 16 bytes at most, and one that isn't there, is
no plain file, can't be read or holds anything but the one word,
space about it aside, is said as nothing, as it is by a node told
of no file, a machine only measured and a node too old to say. One
met empty within 100 ms of its writing is read once more that long
after, before it is said as nothing. An
end keeps it in the machine's record only of the machine that made
its own, as that end's hello said and the record of which machine
made this one weighs it, over a link a key proved, and adds
`heard`, when it heard it by its own clock in milliseconds since
1970, whatever the machine said of that. Of any other machine it
keeps none, whatever was said, and a word that is no such mark
costs a record only the mark. Nothing said is no mark only where
the machine's node answered its end, which a machine says by what
it declares or by `declares_nothing`: an end whose node did not
answer says its machine with neither and with no mark, and the end
that hears it keeps the mark it held, with when it heard it. A mark
said again as it was moves `heard` in the record and nothing else.
A worker machine reads none of its maker's
files, so this is how a session there tells here from away: it asks
its node `"HereMark"` (The Socket), which answers
`{"HereMark": {"mark", "written", "heard"}}`, what the machine it
reads for itself as its maker last said, and `{"HereMark": null}`
where it reads none so, keeps no record of that machine or was said
none: it is not known, never a word that the person is away. The
answer stands as last heard after the link has gone, so
`heard` says how old it is. It asks no other machine and changes
nothing. The node told the file reads it once more, by one look
that waits on nothing, as an act its machine holds to the person's
line is asked, and runs none for a line no newer than an away word
(`typed_within_s`, The Socket). It is the machine's own word, as all
it says of itself is, and opens nothing.

Its `talked` says how much each cell of its own that declares a
subject talked lately, by the address the cell is reached at, in
capitals: the cell's messages in the last hour and a 24th of the
day's, as its node counts them to order a subject's hubs (the `hub`
kind), nought for one that said nothing. Only a node says it, of the
sessions living on its own machine, at most 256 of them, the first
by address: in its answer to `"Machine"`, and so to each of its
links' ends that takes facts, each time the end says the machine. An
end is said a cell's count only once this end has sent it a subject
that cell declares, so a worker hears none of a session on a quest
kept home, and none before the session's presence has crossed. A node
that is another's worker, as a worker machine's is, orders a cell living
on another machine by that machine's count where it says one, since of
such a cell a worker machine holds only the talk carried to it; a node
that is nobody's worker reads no machine's `talked`, and the end of a
link that node keeps itself keeps none in the machine's record; an end
another machine dialled keeps it as said. The record is written as
often as before all the same, each time the machine says itself
measured anew, a minute apart while the link stands. A node that is
another's worker keeps another
machine's for that ordering alone and serves it to nobody: no list
of machines it answers holds one, at its own socket or a worker's.
It reads a machine's count for a session living on that machine and
for no other: a count said under an address that a cell of the
worker machine's own holds, or a cell of a third machine's, is not that
cell's, which stands by what the worker machine heard or its own machine
says. A stub passed on of another machine's session, one that says
`relayedFrom`, is kept without its time and so reads as no session:
it holds no subject and no count is read for it. And one holder
keeps a name, in whatever case, for the hubs, where a holder is a
session that runs, goes by an address and declares a subject. This
machine's own comes first: a session living elsewhere stands by no
name a holder of this machine's lists, its own address or another,
so no machine stands such a name among a subject's fits with other
subjects. Its count is what this node heard under its own address
and each name it lists that no session of this machine's goes by
and no holder of it listed before it. A session elsewhere takes
none of that, by a name
it lists or by its own address, and what one says under such a name
is counted as the holder's, since a tie names a cell by the name
said alone. One elsewhere that goes by the holder's own address is
one cell with it all the same: what it says, and what is said under
a name it lists that no session holds, is counted as the holder's
too. Of
the holders elsewhere that go by one address, the one kept is the
first by its machine's name and then by its id. A session that
declares nothing, or has ended or parked, displaces none. So of lanes
of one quest on two machines, which share the quest's code as their
address, one holds the code: the lane here where it runs and
declares a subject, and then the lane elsewhere holds no hub on
this node; else the lane elsewhere, counted as its own machine says
where it says. A need for its subject is then sent to a name a
session here answers to as well, and one parked here is woken by it.
It is the machine's own
word of its own cells, as all it says of itself is, and moves nothing
but where a need is sent first: a machine that says a false count
puts its own cells first or last among a subject's fits on a worker
machine, which it could as well do by what those cells declare or by
keeping them silent. A count that is no number at or above nought, as
minus nothing is none, a name
that is no address in capitals, and each past 256 are left out, and
a word that is no such list reads as none, so a newer node's word
costs a record only this. It is absent from a machine only measured,
from one whose cells declare no subject, and from a node too old to
say, and a link's end older than the word says and keeps a machine
without it: between two machines it stands only where the node that
counts, the end that says it, the end that keeps it and the node
that reads it each run a build that has it, and where one doesn't the
reading node counts what it heard itself, as before. It is as old as
the machine's last word, a minute while its link stands.

Its `keeps_unattended` is `true` where its node keeps a start that
says nobody attends its session as one nobody attends (`"unattended":
true`, below). The program that would begin the start says it, by its
own build, as it measures the machine: the node, of its own record,
and a link's end where it measures alone, as while its node restarts.
So the word is that program's build's, never read from how the node
runs, and between a take's new form and its node's restart the two may
differ for seconds, where the link's refusal is the net (below). It is
absent from a node too old to say, and any word but `true` reads as
absent, so a newer node's word costs a record only this.

Its `fences_held` is `true` where its node starts an agent's held
session through the launcher the session's fence declares there, as a
Mac's node does, since pi lifts its own fence on a Mac. It is absent
where the node doesn't, as on Linux, where pi fences itself, or where
the node is too old to say, which starts one through the login shell
alone. A Mac whose `declared` says `pi_fences_itself`, as one whose pi
lays a sandbox profile round each command it runs does, is started as
Linux is, since pi can't reach its own state within the launcher. There,
an agent's held start in a fence that runs the realm's agent program, or
`pi`, named bare, after at most `env` and only these variables:
`PI_SANDBOX=strict`, `QUEST_WORKFLOW_AUTOLOAD_ID` and
`QUEST_WORKFLOW_FIRST_WORDS` (each a plain word), and
`QUEST_WORKFLOW_FIRST_TEXT` (any text but one starting with `!` or
`/`, which pi would take for a command). It runs either directly, with
only `-c`, `--continue`, `--session` and a session's id and a prompt
last starting with none of `-`, `@`, `!` or `/`, and last of all,
after a prompt or an id, at most `--model` and a model's name as a
sprout names one (letters, digits, `-`, `_`, `.`, `/` and `:`, opening
with none of `-`, `/` and `.` and holding no `..`), or through `sh -c`
and a script that is the program alone or the program, `--session` and
a session's id, word for word. An id, by either way, is letters,
digits, `-` and `_`, opening with no dash, so neither a flag nor the
path of a log stands where one belongs. A model after anything else,
as after `-c` alone, goes through the launcher: a lane's first words
and a reopened session's id are the two things a node words one after.
That start, or a carried session's arrival word for word, starts with
`PI_SANDBOX` set to its fence, beside the fence `PI_FENCE_DECLARED=1`,
so pi fences its commands so. On a machine whose `declared` says
`pi_fences_itself`, a sprout's own command, word for word, starts so
too, as the `pi` it runs: within that machine's launcher the command's
login shell reads no profile of the home and finds no `pi`. On every
other machine a sprout's own command starts within the launcher. On a
Mac pi lifts the agent fence it is told, so a Mac whose `declared`
says `pi_fences_itself` is placed no start that would begin there
in the agent fence (`lifts-fence`, below); a start held strictly
fenced is placed there and begins strictly fenced. Where
the node's sessions run as an
account of its own (`--worker-uid`, The Worker Socket), as a worker
machine's do, pi fencing itself would run as the node's account, which
opens the node's socket; so there every start held in a fence its
machine declares a launcher for, strict as a sprout's or the agent
fence, starts within that launcher, the person's relayed ones too, and
one in the strict fence that names no folder is refused as below. A
start there in no fence, or the unfenced one, whether placement or its
caller chose the machine, as the person's cloud work and carries are, is
held in the agent fence and starts within its launcher, so it ends in a
live session as that account and never as the node's own, which holds
the node's link key. A machine there declaring no launcher for the agent
fence refuses it before anything begins, as
`` skiff can't start this held session unfenced: `` and why. Any other
command an agent holds in a fence starts within that fence's launcher,
as its runs do, or nowhere
where none is declared, since through the login shell alone it would
run as the account does. A start relayed as the person's, as a carried
session is, is held in the fence it was sent declaring, which its
sender placed it in, whether or not its node fences held starts; the
person's own declares none and starts as it always has, except where
sessions run apart, where it is held in the agent fence, as above.

A kit is a whole path holding no colon, which the node refuses
otherwise. Its tools come first for every session and run, an agent's
fenced ones too, so it belongs where no agent can write, such as the
Nix store. The node checks it once, as it starts: where an account but
root could change the way to it, any link on that way among it, its
`bin` or anything in that, hidden entries too, or where a tool leads;
where it resolves to a folder holding a colon; or where it isn't there
or its `bin` can't be listed, the node refuses it, still starting but
putting the kit on the path of nothing it starts, and says why at its
start and in its machine's `kit`. A tool an agent could replace would
otherwise run as every session and run that asks for it, other
machines' among them. A kit it carries goes on a run's path as the
folder it resolved to when checked, so a link repointed since changes
nothing for a run until the node starts again. A session the node
holds is told the kit by the path the node was given, read as its
hold starts: where that is a link, the session's path follows it for
as long as it is held, so what is laid behind the link later is what
the session finds, and a machine laid anew is one its held sessions
find the tools of. The check found that no account but root could
repoint that path; what it leads to later is checked by nobody until
the node starts again. Where the path can't be read as a hold starts,
that hold is told the folder checked and keeps it, and the node's log
says so, once until the path reads again. A kit named by its store
path moves only as the node is started again, and a session held
through that keeps the kit before. The check reaches only what the
node starts from then on: a session already held keeps the words it
was started with, a kit since refused among them, until it ends, and
one held by an older node keeps the folder it was started with.

A session the node holds within a launcher its machine declares has
its holder told where that launcher is declared, beside the
launcher's words (`holder --within-follows`): the file, the accounts
that may write it, the fence it is declared for and how many of the
words are the launcher's. The holder reads the launcher there as each
start of its program begins, the first too, held to all the node
holds one to, and starts the program within it in place of the words
its hold was begun with. So a machine laid anew is one whose held
sessions start within its launcher from their next start on, and with
it whatever that launcher names, the pi and the tools among them,
with no hold ended. The node's log says a start within another launcher
than the last: `` hold 1a2b3c4d starts its program within the
launcher ``, the file, `` declares now, ``, that launcher's words,
`` , where its last start ran within `` or `` , where its node began
it within ``, before any start, and the words before. Where the
launcher can't be read as a start begins, that start runs within the
one its last start ran within, or the one its node began it within
before any, and the log says so and why, once until the launcher
reads again; each start asks for it again, and nothing is parked or
ended for it. A pi that fences its own commands, and a hold from a
terminal, run within no launcher a machine declares and are told
nothing to follow. A holder is the build that began its hold, so a
hold that a node from before this began keeps the launcher it began
within until that hold ends.

Where the words after the launcher's cut the session's tree, or make
a folder of its own, they name the program the machine declares for
that, and a launcher takes them for a session's start only where the
program is the one it declares itself. So the holder is told that
word too, as `tree` beside the rest: `{"word": 9, "key": "cut"}`,
`word` the program's place among the words the hold runs within,
counted from 0, and `key` the key of `trees` it is declared under,
`cut`, `repository` or `own`. As each start begins the holder takes
the program declared under that key from the reading it takes the
launcher from, and starts with it in the place of that word, so no
start pairs the launcher of one laying of the machine with the
program of another. The log says a start with another program than
the last as it says one within another launcher, `` with the
`trees.cut` program `` standing for `` within the launcher `` and
`` with `` for each `` within `` after it. Where the launcher can't
be read, the program its last start ran with stays beside the
launcher that does, and the log says so of each. Where the launcher
is read and the file's `trees` name no program under that key by a
whole path, the start runs within that launcher with the program its
last start ran with, or the one its node began it with before any;
nothing is parked or ended for it, each start asks again, and the
log says so once until one is read, ending `` its `trees.cut` names
no program by a whole path ``. Such a start is the launcher's to
take: a launcher that takes the words for a session's start only
where they name the program it declares itself runs these as a plain
command. The log says an unread program again where the reason it
isn't read changes, from the launcher unread to the program alone or
back.

The holder puts a program only in the place of a word that, as the
hold was begun, stands after the launcher's words and is a whole
path. Told of any other, it changes no word after the launcher's,
and the log says so once: `` hold 1a2b3c4d is told word 8 of those
it runs within is its `trees.cut` program, and no whole path stands
there after its launcher's words, so every word after them stays as
its node began it ``. A `tree` in a shape a holder doesn't read, a
key it doesn't know among them, is read past, and that holder
follows its launcher alone, as does one a node from before this
began, which keeps the program it began with until its hold ends.
Every other word after the launcher's, the tree's name and what it
is cut of among them, and the login shell stay as the hold was begun
with them.

So a node meets holders of builds before its own, and is held to
them: what a node does of a holder, the files it writes for one to
read and what it reads of one, is right for a holder of any build
since the commit `nix/older.nix` names. What this page says a holder
does is said of a holder of the node's own build, and of an older one
only where it says so. A check runs a holder built from that commit
under the node of the tree the check runs in
(`vm-an-older-holder-runs-under-this-node`), in one exchange of the
two: a session naming its hold's next start, which the node names
where the hold was begun as a node begins one, and the older holder
starts within its launcher, and which the node refuses where a hand
began the hold with the launcher among its program's own words.
The turn a holder asks before a start that resumes a session is asked
of the node where a hand began the hold, before its program's first
start, and held to no answer. What else passes
between a node and a holder (a hold ended, woken, steered or parked,
a start that failed) no check runs with an older holder; a case of
each, and of the turn, is one more case of that check. The commit is
named in that file alone. It moves to a later one only by a change
that says so, and only once no hold on any machine was begun by a
build from before the commit it moves to. A node doesn't read which
build a holder is, so of a holder from before the commit only what
holds of every holder is promised: the node names its hold no next
start unless it reads the holder's own words and finds it told a
launcher and a login shell (The Worker Socket). So a session whose
holder was told no launcher or no login shell, or whose holder's
words can't be read, is refused, runs on as it is and is told why.

Its `room` is the room it has for more work, as the harness's machine
queue says it, since that queue is what starts work there: `said_at`,
`memory_available` in bytes, `pressure` (`cpu`, `memory` and `io`, the
share of the last ten seconds some work waited on each, in percent),
`takes` (how many more `builds` and `vm_tests` it would start now, which
says nothing of a session) and `over`, the queue's limits the machine is
at or past now, as the queue judges them: `memory`, when it starts no
work, and `cpu`, when it starts no build beside a VM test. `over` is
empty when the machine is past none, so `takes` of none with nothing
`over` means a full queue, not a pressed machine, and `null` from a
queue too old to say; a limit a reader doesn't know is left out of
what it reads, so the room reads as under it there. Its `saturated`
is whether its own node judges
its processors saturated: from processor pressure 85 or more until it
falls under 75, a band about the line of 80, so a machine whose
pressure swings about the line doesn't flip with each reading. A link
the node keeps says the node's one verdict, and one another machine
dialled says it as the node answers; a dialled link whose node doesn't
answer within five seconds measures for itself and says none, so it is
judged by the line. A node with no room to read, or told its host's
verdict, forgets its own, and one restarted starts with none held. It
is left out of a room a node too old to judge says, and placement then
judges the pressure by the line of 80 alone. Its `cpu_minute` is the
share of the last minute some work waited on a processor, machine-wide,
in percent, as its own kernel says it (`some avg60` of
`/proc/pressure/cpu`), which no queue's record carries; it is left out
where the kernel says none, as a Mac's, or by a node too old to read
it. Its `memory_full_minute` is the share of the last minute all work
at once waited on memory, machine-wide, in percent (`full avg60` of
`/proc/pressure/memory`), left out as `cpu_minute` is, and its
`io_full_minute` the same of its disks (`full avg60` of
`/proc/pressure/io`), left out alike; where its `kept_lively` has
`io_full` and names `io_full_from`, control groups as paths below
`/sys/fs/cgroup`, it is the worst of their `io.pressure` instead, since
machine-wide a task held back by its own cap, as a capped survey of the
disks, counts as waiting on them; where one of them says none, as a
misspelt group, one not a name, or one not a path below that root,
the machine's minute is read beside the rest, the stricter, and said
on the node's log with why, those not names in one line as written;
where the machine says none, the rest are read without it, and where
nothing reads, the part holds nothing, which the log says. A ceiling
with no `io_full` says nothing of its groups and reads the machine's
minute. A group that is gone while nothing runs in it reads as one
that says none, since it can't be told from a misspelt one, so a
ceiling names groups that stay, as a slice a unit always runs in.
Its `in_hand` is the heavy runs its queue has in hand, as its harness
counts them in the record's `room`: `running`, those running now, of
every kind; `waiting`, those asked and not yet started; `cores`, the
cores those running said they use, as `said`, the sum, and `unsaid`,
how many of them said none, so `said` is all of theirs only where
`unsaid` is 0; `waiting_cores`, the same of those waiting, left out
by a harness that doesn't say it; `turned_away`, the runs it
turned away of late for want of cores, as `runs` and `cores`, the sum
they asked, left out by a harness that turned none away, which
leaves it unwritten; and `memory` and `waiting_memory`, the memory
those running and those waiting said they take, each as `said`, the
sum in bytes, and `unsaid`, how many of them said none, read from the
record's `runningMemory` and `waitingMemory` and each left out by a
harness that doesn't say it. It is the harness's count
said as written, for whatever sends a heavy run to the machine with
cores free, and nothing that places a session or eases a machine
reads it: a run that names `cores` or `memory` is placed by it
(`Place`, below), and no start may name them. The machine's own
queue takes such a run or turns it away
whatever is said here, so a count too low costs its reader a try, and
one too high sends a run elsewhere for as long as the record says so.
It is left out where the record's `running`,
`waiting` or `runningCores` is missing, named twice, a list or no
count, as a harness too
old to count them writes it, where `running` names one kind of run
twice, since which was meant nobody can tell, where the room is the
kernel's with no record told or found, and by a node too old to pass
it on; a
part of it that is no count is left out alone. A node from before
kinds named twice were refused sums the last of each, a count too
low as above. A machine within another says none,
though its room is its host's: the runs are its host's queue's, which
the host says, and said by both they would be counted twice. From a
record the node is told of, it is as old as the record's heartbeat,
which may be two minutes from the node's clock either way, whatever
the room's `said_at`, which is then the kernel's.
Its `lent` is who holds the room whole and until when, where its
queue lent it to one run that must be alone: `to`, who borrowed it,
as they named themselves to the queue, and `until`, when the
borrowing ends, read from the record's `room` as `lent`, a `to` and
an `until`. It is left out of a room nobody borrowed; where the name
isn't letters, digits, `.`, `_` and `-` from a letter or digit on,
forty at most, since it is a session's word shown to people; where
the end is no time, isn't ahead of the node's clock, or is over a
day ahead, the most such a queue lends its room for; and where the
part is named twice or a list. The end is said as the node writes a
time, whatever offset it was written by. A node holds a `lent` it
hears from another node to the same name and to an end that is a
time, said again as it writes one, and passes on none otherwise; it
doesn't hold that end to its own clock, since the fact is as old as
its room's word. A queue that lends its room turns every other run
away until then and says every core as held in `cores`, so a run
that names `cores` is placed elsewhere by those and no start reads
`lent` to place by: it says whom to ask for the room. Only the look
that eases a machine reads it, and leaves the room out for as long
as the record goes on saying so (see A Machine Easing Itself). Its
`store_main_age` is how old, in seconds, the newest commit of the
main line is that the room's store of sources holds, read
from the record's `storeMainAge`: a tree cut from a store long
behind waits on all that came since, so whoever places work there
reads it first. It is said as written and judged by nothing
here, and left out where the harness read none or what it wrote is
no whole count. Its `lacks` is what a session started there would
lack in its first minute, a list of names, as `tool-gateway` where
the account its sessions run as lost that token at a restart: read
from the record's `lacks`, one text of the names with a space between
each, and an empty list where the text is empty, so a room that says
it lacks nothing is told from one that says none. Each name is
lowercase letters, digits and `-` from a letter or digit on,
twenty-four at most, eight names at most and none twice, since they
are a session's word shown to people, and never `folder`, whose key
would be the node's own `lacks-folder`; where any isn't, where the part
is no text or is named twice, none is said, and a node holds a
`lacks` it hears from another node to the same names; one it hears
that is no list of texts is none said too, and the rest of that room
stands. A `lacks` said and not read lays no taint, so the room takes
sessions as one that says none of it, and the node's log is told how
it was unread, never the words: too many names, a name twice, one too
long and one the node keeps are each told apart from names that
aren't plain, each way once an hour and each with a line of its
own, sixteen ways in all, kept apart from the eight lines an hour a
machine's unknown state is told by. A machine whose
room lacks anything carries a taint for each, below. Each is left
out as `in_hand` is: by a machine
within another, whose host says its own, by a node too old to pass
it on, and where no record is told or found; but the `lacks` a
machine within another says is its own queue's, where its own login
keeps a record, since a session started within is fed there, and
never its host's. It says none where it is told of a record another
account keeps, which it reads no more than its own login's then, or
where its host's word says no room: it says no room of its own
there, so nothing of what a session within would lack.
A node told of a record, or that looks for one, watches its folder.
Where what the record says is lacked becomes another than the node
read last, the end of each of its links says the machine anew at
once, as for its `here_mark`, the record read no oftener than once a
second (RETRIES.md, section 16). So a machine given what it lacked
is read as lacking it a second more at the most by a node whose
link with it is woken so; a link another machine dialled that is
from before `machine_moved` says it at its next keep. A record
nobody kept within two minutes is no change of the file, and is said
at the next keep, a minute apart at the most, as is every move where
the folder can't be watched, which the node's log says once.
Its `lacks_unsaid` is why it says none of that, where its node is
told of a record, or finds one, that says nothing: one line of 160
characters at most, as `its queue's record isn't there: no queue
keeps it yet, or this node was told the wrong file` from a worker
machine's boot until its keeper first writes the record, `its queue's
record wasn't kept within two minutes` where its keeper stopped, and the
record's fault where it can't be read as one, the file's path and
what it holds left out, what would part a line left out too and the
rest cut at the bound. It holds no age and no time, so one fault says
one word at every look; where a record stops reading as one is the
only part that may differ from one bad write to the next. It is left
out where the room says what it lacks, where a record kept leaves
that out, as an older harness's does, and where no record is told or
found; a machine within another says none of its host's. Every such
word opens `its queue's record` and a space, and none holds a mark
that turns the way a line reads (U+202A to U+202E, U+2066 to
U+2069): a fault's are left out as what would part a line is. A node
holds one it hears to the same line: what is no text, opens
otherwise, is longer or holds a control, a line separator or such a
mark is none said, and the rest of that room stands, as it does for
a node older than the word, which reads the room without it. So a
word that opens as no node's does is never passed on, and a later
build's word that opens otherwise goes unheard by a node of this
one. Known wrong: past its opening a word is held to its length and
its letters alone, so one that opens so and says what no node would
is heard still. A machine whose room says it carries `room-unsaid`,
below.
Where no queue's record is written at all, as on a worker machine made
in the cloud, which runs no
harness, the room is the one its own kernel feels: `memory_available`
from `MemAvailable` in `/proc/meminfo`, `pressure` from
`/proc/pressure`, `takes` of none, and `over` judged by the node's own
lines, `memory` from memory pressure 10 and `cpu` from processor
pressure 70. These are the readings of the kernel the node runs on, so a
node in a container says its host's. A node is told of a queue's
record another account keeps, as the account that runs a worker
machine's sessions keeps one, by `mycelium node --queue-record FILE`,
the file named whole from the root or the node refuses to start. A build
from before the flag refuses it, so a unit names the file as
`MYCELIUM_QUEUE_RECORD` in the node's environment instead, which such a
build reads past; a node given it there starts itself again with it as
the flag and without the variable, as with a key below, so nothing the
node starts is told of the record. Either left empty tells the node of
none, and so does a name not whole from the root in the variable, which
the node says in its log and starts: a node kept down before its start
is counted could be mended by no take.
A node told of none looks for one at a fixed name, `queue.json` in the
`mycelium` folder of its data home: the folder `XDG_DATA_HOME` names,
or `.local/share` under its home where that is unset or says nothing.
It looks nowhere where it has neither or the folder isn't named whole
from the root, and never in a temporary folder, which any account may
write. Looking nowhere, it says so once in its log as it starts,
naming the folder, or that it has none, and how one is named.
So a room has three records and one speaks at a time: the one
its node is told of, there or not; told of none, the one found once
anything of that name is there; and only where nothing is, its own
login's. One found is read by every rule of a told one below. One
found that is stale, too long, a link, no plain file or unreadable is
not passed over for its login's, so a keeper that stopped never reads
as an idle room, and it speaks so for as long as it is left there, a
restart of the node changing nothing; one behind a fault of its
folder's is taken as there, and one whose name sits below a plain file
as not. So on a machine whose kernel can't say its room, as a Mac,
anything of that name leaves it no room, as a record told would.
Whoever may write the node's data home so says what its room has in
hand, and with that where runs needing cores are sent: on a worker
machine the account its sessions run as, and on a person's own machine
the account whose login's record says its room already. Where it is told
of one or finds one, the room is still its kernel's and only `takes`,
`in_hand`, `lent`, `store_main_age` and `lacks` are the record's,
`takes` of none and the rest left
out where nobody keeps it, when `lacks_unsaid` says why: the record
is a session's
word, so its memory, pressure and limits are never read, and of what
is read only `lacks` places a start, which it can only keep off the
machine the record is written on: a start, a carry or an eased
session, and never a run. Where nothing is read `lacks_unsaid` only
weighs against that machine for the same three, and keeps none off.
A start so refused everywhere it could go
is a start refused, so it may have a stopped machine started or, where
the start may cost, a machine made, as any refusal may. Its `lent`
places no start: it keeps only
an eased session off that machine, at the look of the node easing
itself, for as long as the record goes on saying so: the node that
reads the record reads an end over a day ahead as no lending at
all. Such a record
is read only as a
plain file of 64 KiB or less, never through a link or a pipe, and is
kept by nobody once its heartbeat is two minutes from the node's clock
either way. One that isn't there, can't be read, is no record or is of
another shape takes none too, and of one it is told of the node says
why in its log, once
when that begins or changes and once when the record reads again; a
fault that differs from the last only in its numbers, as where the
record stops reading, is the same fault. Of one found its log says
what it does, once each time that changes: that it is read for the
room, that nobody keeps it, why it can't be read, by the same rule of
a fault's numbers, and that it is gone and its own login's is read
again. What it last said isn't kept past the node: one started with
none there says nothing until one is, and one started with one there
says what that does. A
node told of such a record or finding one no longer reads its
own login's for its room, so that one gone stale no longer makes the
room `null`; whose work is queued is still read from its own login's.
A link another machine dialled measures by itself while the node
doesn't answer it within five seconds, as while it restarts, and is
told of no record, whatever its node is told of: for that minute it
says the room by one found in
its own data home, else by its own login's, of none on a worker machine.
Untold and finding none, the room is `null` where its own login's
record is of another
shape or unwritten for two minutes, since a harness that stopped is a
fault no reading should hide; told or not, where the
machine runs within another and its host's word has lapsed, since its
kernel doesn't see its host's work; and where its kernel can't say all
of its pressure and memory free, as a Mac's. A machine keeps no reserve
of mycelium's: its own slices keep its person's share.

Its `declared` is what its configuration says of it, which can't be
measured: `reach`, the networks work there always reaches, such as
`internet`; `probes`, the networks it reaches only some of the time,
such as a laptop's `home`, each by a probe: `{"connect": "host:port"}`,
an address a connection opens to only while that network is reached, or
`{"run": [program, words]}`, a command run with no shell that exits 0
only then, for a network no address tells apart, such as one known by
its Wi-Fi or a tunnel's link (a probe a reader doesn't read is kept and
said on as it was said, so its network keeps its name and reads as the
machine says it reached);
`outlives`, what a session held there outlives (`window_close`,
`node_restart`, `sleep`, `reboot`; a word a reader doesn't know is left
out of what it reads); `costs_money`; and, where said, `costs`, what
an hour of work there costs, in an offer's own words,
`{"hourly": "0.47", "currency": "USD"}`, and `called`, a name a person
can say for the machine, one line of at most 64 characters. Of a
machine a node made, that node says both, the cost its offer said and
the name its make gave, and that word stands over the machine's own;
where its make gave no name the machine's own stands, and of a
machine it didn't make, reached by a `--via` whose `--via-marks` say a
cost, that cost stands the same way. Of any other machine its own
configuration may say them, and a node that neither made a machine
nor marks it so says of it only what the machine says itself. Of a
machine whose make a node can't be sure of, one named by what is left
of a line it couldn't read, or one it keeps a make of while its book
can't be read, that node says neither; a machine it keeps no make of
says its own while the whole book can't be read. A machine that
declares nothing is given neither for its cost or its name alone: one
whose marks, its make's or its `--via-marks`, say a reach or a taint
is already said to declare those, and carries its maker's cost and
name beside them. So does one that carried the world taint and keeps
it once the doubt of its make has lifted: it is said to declare that
taint. One whose make is still in doubt is said to declare the taint
too, and neither its cost nor its name, as above.
One nobody says is left out, and so is one said in a
shape a reader doesn't read, a cost that is no decimal written out in
a three-letter currency or a name that is empty, longer, of more than
a line or of a character that isn't drawn, with all else the machine
declares still read, and the reader's log says once, for each way one
can be unread, which it left out and why: whoever shows a machine
shows that none is said, never a guess;
`taints`, what it refuses, each a `key` work tolerates it by, an
`effect` (`never`, or `prefer_not` while anywhere else will do; a word
a reader doesn't know reads as `never`, and is said on so) and
`why`. A probe, a word of `outlives` and an `effect` are passed over so
only in another machine's word: what is a machine's own to say is read
whole or not at all, so its configuration holding such a word reads as
declaring nothing, and a `--via-marks` word or a provider's offer
holding one is refused, each naming the word; and, where given,
`cores`, how many
processors work there may use
when the machine lists more than it is given, as a virtual machine held
to a share of its host does, which its `cpu`'s `cores` then says;
`sessions_at_most`, how many sessions it holds at most, live (busy or
idle) and placed there unshown counted alike, where its room would run
short before its pressure showed it, as a small virtual machine with one
worker home does;
`lends_with_sessions`, the share of its cores it lends to runs while
it holds sessions, a number from 0, none of them, to 1, all of them,
read as no share in any other shape, which spoils nothing else
declared and is told to the log by that shape alone, and a machine
that declares no share lends all; and
`agents`, by realm, the command an agent session starts with there, such
as `{"personal": "pi-claude"}`, of which a realm hears only its own; and
`leaves_at`, the time it leaves the realm, as a machine lent for a while
does, in RFC 3339, after which it is no longer one of `"Machines"`, a
leaving the node itself said standing whatever any link, its own or
one the machine dialled in, says of the machine after, until the node
makes a machine of that name again (written to the machine's record
too, but kept in the node's memory and applied as it reads its
machines, so only the memory's word stands over a link's: a record a
session may write is never read back as the node's own leaving, and a
node started again has only the record's word, until a link puts it
anew; the earliest such leaving stands, a machine that declared
nothing reads out of reach instead, and a make of the node's realm
found ended ten minutes on, no link reaching its machine, has that
said left where it is listed, once a run of the node and whatever it
said of its own leaving, but not where a make of the same name was
booked since); from ten minutes
before then, its node puts a steer into the inbox of each session
running there, once, saying when it leaves and to commit and push, to
put what can't be pushed and a note of what's next where its work is
shared, and to stop, with `from` `"machine"` and no `act`.
A machine on its battery below 20% is let sleep, so its node puts the
same kind of steer, once while it stays below, saying to commit and push
and put the rest where its work is shared, though not to stop, since a
session waits out a sleep; once it charges, the next time it runs low
says so again.
Where given, `within` names the machine it runs within, as a virtual
machine does its host, and a file the two share, `{"machine": "...",
"file": "..."}`; its `power` and `room` are then its host's, as the host
last said them there, while that is under two minutes old, since it
reads neither of its own truly. A host declares each machine within it
in `hosts`, in the same shape, and its node writes its `power` and
`room` to each file each minute, whole.
Where given, `basin` names the basin it is one of, as each cell a
basin makes says it, so a map can draw the basin once rather
than every cell in it: lower-case letters, digits and hyphens, at most
63, read as no basin in any other shape, which spoils nothing else
declared. It is the cell's own word and only ever drawn, never weighed
in placement.
Where given, `needs_in` says what work sprouted here needs wherever
placement sends it, as `[{"folders": ["src/inner"], "words":
["forge.example"], "needs": [{"reach": "inner"}]}]`: a sprout begun
in one of `folders` or below, each within home unless whole, or whose
words hold one of `words` in any case, needs each of `needs`. Folders
are judged within home as it is on disk too, through any link home is
reached by, and home itself names no work. A rule not in the shape
this build reads is left out, and the node's log says which and why.
A rule naming `cores` or `memory`, here or in `prefers_in`, is read
without them, and the node's log says which of each: both are a run's
needs, and a sprout naming one would be refused as it starts (below),
in words naming no rule. The rest of the rule stands, so what else it
needs still holds its work; a rule preferring nothing else then
prefers nothing, and is left out as one that does.
Only a sprout placement chooses for
gains them; one naming a machine, asking
needs of its own or staying here is started as asked. A need met only
by a probe is met as the probe last answered, so while no machine's
probe answers, such work is refused, saying why each machine missed,
rather than started where it can't work. A `Start` gains nothing,
since its asker says its work whole.
Where given, `prefers_in` says what work sprouted here would rather a
machine were, and where it then begins, as `[{"folders": ["repo"],
"words": ["forge.example/repo"], "prefers": [{"machine": "tern"},
"cloud"], "begins_in": "repo/trees", "told": "Cut a tree of your
own and push each commit."}]`: a sprout `folders` or `words` name, as
`needs_in` judges them, gains each of `prefers` after its own, so
placement ranks a machine meeting more of them first and spreads alike
work among those meeting as many. A machine `prefers` names by name
is named as work needing it names it, so a worker lent or paid for
takes it; yet it only ranks, so it opens no machine booked for
another, and work asked on a worker stays there unless it needs
another, or needs the machine its node says made it, as a lane a
session there sprouts on that machine does. Preferring
what a worker is, as `cloud`, names none: where every cloud machine is
lent or paid for, `cloud` alone sends work to none of them, and a rule
names the one it means. Only the first rule naming it applies, and
`prefers` names at least one thing. Where it names `begins_in`, going
down from home or whole, the sprout begins there instead, still
strict: a folder each machine it would rather go to has, as the
folder a repository's trees are kept in, where `told` says how to
cut one. It moves only where this machine has that folder too, so
work kept here begins where it can, never where it leads to home or
a folder holding home, however home is named, and it's named as the
rule names it, not where a link here leads, so each machine begins it
in its own. A
sprout naming its own folder with `--in` moves only where that folder
is one of the rule's, never for its words alone; one begun where its
asker stands names none. Each is judged on the disk the sprout was,
so an agent's never begins where it couldn't reach. Its session is
told where it was asked to begin, then `told`, and the node's log
says it moved. Moved, it needs what `needs_in` declares of the folder
it begins in as well as the one it was asked to begin in.
A sprout staying here only because its folder is a tree no other
machine has is set free where its rule moves it and `needs_in`
declares nothing of either folder, so a preference never sets a need
aside; freed, it needs nothing and may still fall back here, beginning
in the rule's folder wherever it lands. A worker keeps the work it
takes, so `prefers_in` moves none there. A preference never narrows
where work may go: where
no machine it would rather takes it, it goes where placement
chooses, or waits or is refused as it would have been anyway. A
sprout naming the judging machine is started as asked. One naming
another, by `--on` or `--need machine=`, has no more of this
machine's folders than one placed, so its rule moves it as it would a
placed one, and it stays on the machine it names; one asking needs of
its own gains them too. A rule not in the shape this build reads is left
out, as with `needs_in`.
Where given, `trees` says how a start here cuts a tree of its own for
the zone it carries (a start's `zone` below), as `{"cut":
"/nix/store/…/bin/room-tree"}`: `cut` is a whole path to a program,
run as `CUT NAME ZONE` within the launcher of the start's fence, as
the same account, from the folder the start begins in, before each run
of its command: the first and every one after a park, so a command
the program names for its next begins in the tree too. It cuts a tree
called `NAME`, a name the node makes afresh for the start and gives
each run alike, with `ZONE` checked out, a path within the checkout
and never a revision or an option, or takes up the one it cut
before by that name, adding `ZONE`, and prints alone the whole folder
to begin in; the command then begins there, where the folder ends, not
by any link on the way. Where it ends non-zero or prints no folder it
enters, the session's error output says no tree was cut for the zone,
and the command begins where it would have; but a start whose
`strict` is set, or that the node judged an agent's, and that is in
its home for want of a folder, naming
no `folder` or one that isn't there, has nowhere else to begin, so
its command isn't run and it ends non-zero, that line its last words,
at its first run and at each after a park alike. Nor is a command
run, whoever asked it, where one of its own words is `--session`, or
opens `--session=`, which resumes a session: begun where it stood, pi
would ask whether to fork that session into the folder, of a terminal
nobody may be at. It ends non-zero, its last words `mycelium: no tree
was cut for ZONE, so the session it resumes begins nowhere`. Only a
whole word of the command is read, never the words of a script it
runs. But a session that itself began where it stood, its first cut
having failed, keeps its log under that folder and must wake there.
So where the command is run with no tree cut, the words first run
`mycelium holds self stood`, by their path, once, reading and saying
nothing of it, which has the node mark the hold, `<id>.stood` (The
Worker Socket); an ask that fails, or isn't answered within five
seconds, leaves the run as it was. A run whose holder tells it the
hold is marked, `MYCELIUM_STOOD=1` (A Held Session), runs no `cut`
and enters nothing: its command is run where it stands, a resume
among them. Once marked, a hold cuts no tree again, so a hold whose
first cut failed never gets a tree for a later fresh command; and
nothing takes the mark back, since a taking back that failed would
leave a session begun in a tree to resume outside it. A start with
nowhere else to begin heeds no mark. A hold keeps the words its
holder was started with, so one made by an earlier build is as that
build made it. An agent's is one an
agent asked of this node, one this node placed in a fence, or a relay
it took as an agent's; a relay taken as the person's, a worker machine's
maker's among them, begins where it would have whatever fence it
declares, since nothing a start says tells a worker machine an agent's
from the person's own. A start whose tree
is cut
needs none of the folders its asker named, strict or not, since the
cut gives it the one it works in: where its `folder` isn't there, it
begins in its home, and a cut that fails leaves one whose `strict`
isn't set there, with the cut's line in its error output.
So a `cut` finds its checkout by its
own paths, never by the folder it runs in. What a start's fence needs
of its folder it still needs: one within the strict fence never begins
at home (below). A start no launcher runs,
one pi fences itself among them, cuts none. A `trees` not in this shape,
or whose `cut` is no whole path, is left out, and the machine cuts none.
Beside `cut`, `trees` may give `own`, as `{"cut": "/bin/room-tree",
"own": "/bin/room-own"}`: a whole path to the program that makes
a sprout's own folder, for a machine whose launcher runs its sessions
as another account than its node's, whose home the node can't write.
A start asked for with no repository names such a folder (a start's
`folder`, below). One held strict, run by a launcher as another
account, with no tree cut for it, goes within that launcher's words
and then `sh -c WORDS
own OWN NAME`, the shape of a cut's with `own` for `cut` and no zone,
`NAME` the folder's last part, a sprout's id; a launcher that begins
its sessions afresh reads them by their place, as it reads a cut's.
The words run `OWN NAME` as the session's account, from the folder
the start begins in, reading nothing, before each run of its command.
The program makes the folder `NAME` under that account's
`.local/state/mycelium-sprouts`, closed to every other account, or
finds it standing, and prints the whole folder alone; the command then
begins where that folder ends. A link in what the program printed is
followed, so it is the program that makes each part itself and
follows none.
Where it ends non-zero or prints no whole folder the words enter, the
session's error output says `mycelium: no folder of its own was made
for NAME, so it begins in FOLDER`, and the command begins where it
would have, its sessions' home: no start is refused for it. The node
answers such a start as begun in the folder the program is to make,
`.local/state/mycelium-sprouts/NAME` in its sessions' home, before
the program has run, since it can't see what the program makes; its
holder stands in that home. Of a program that fails, only the
session's error output says where the command began. A machine that
gives no
`own`, a start whose tree is cut, and a start the node's own account
runs, whose folder the node makes itself, are as they were. An `own`
that is no whole path is left out alone, and the machine cuts its
trees still; a build from before the word reads none.
Beside those, `trees` may give `fell`, as `"fell": "/bin/tree-down"`:
a whole path to the program that takes down a tree `cut` made. Run as
`FELL NAME` as the session's account, within its launcher, with
nothing on its terminal, it takes down the tree called `NAME` that
this machine's `cut` made and prints nothing; or ends non-zero, saying
why, and the tree is left. It refuses, itself, a tree a session holds
and one that holds work its repository doesn't, since it alone can see
the tree. The node runs it for a tree it cut when nothing may begin in
that tree again: the hold it was cut for lies there no longer, nothing
the node keeps of a hold names the tree, and no carry that took its
session from there is on its way. So a tree stands while its hold is
parked, for the day in which a hold that ended with nobody asking may
be regrown, and until a carry of its session has landed. The node runs
it once for a tree, within the launcher of the fence its session ran
in; where it ends non-zero the tree stands. Where it fails any way
but one, the node's log says why and the node runs it for that tree
no more. One end is run again: where the program ends 75, as one that
can't judge the tree now does, the node runs it for that tree again,
ten minutes on at the soonest, and the node's log says why at the
first such end alone. Known wrong: a tree cut for a start whose
session never stood in its hold is taken down by nothing; and a node
stopped between taking away what is due and the program's end leaves
that tree standing, with nothing due of it. A `fell` that is no whole
path is left out alone, and the machine cuts its trees and makes its
sprouts' folders still; a build from before the word reads none, and a
machine that gives none has no tree taken down.
Beside those, `trees` may give `repository`, as `"repository":
"/bin/repository-tree"`: a whole path to the program that cuts a tree
of a repository this machine has a checkout of. A start whose `zone`
is a repository as a node spells one, `<host>:<owner>/<repo>` in
small letters and 160 bytes at most (a start's `zone`, below),
begins behind it as a start carrying a zone
begins behind `cut`: it is run as `REPOSITORY NAME
<host>:<owner>/<repo>` in `cut`'s place and on `cut`'s terms
throughout, its mark and a resume among them. It cuts a tree called
`NAME` of the checkout this machine has of that repository, at the
trunk its origin has, or takes up the one it cut before by that
name, clones nothing, and prints alone the whole folder to begin in;
it ends non-zero, saying why, where this machine has no checkout of
that repository. A machine that gives none cuts no tree of a
repository, and a start carrying one starts there as before. A
`repository` that is no whole path is left out alone, and the machine
cuts its trees still; a build from before the word reads none, and
takes a `zone` that spells a repository as no zone a cut is given.
Where given, `carry_takes` says what the program that lays a carried
session's work down on this machine takes, as the one line that
program prints of itself: a string of one line, its ends trimmed, with
something in it, 400 bytes at most and no control character, line
or paragraph separator or format character. A file named `takes`
beside the configuration file says the same line and, where one
stands there, stands over the configuration's own word, so whoever
lays that program writes it anew with nothing else touched, by
renaming a whole file into place: it is read each time the
configuration is, through no link and waiting on no pipe, and a file
past 402 bytes is no line whatever it opens with. A word in the
configuration that is no such line is left out and spoils nothing
else. A file that stands there and is no such line, a link and a
pipe among them, leaves nothing said, the configuration's own word
neither, and the node's log names it with why: once as it first
says none for that reason, again each hour it still does, with how
many readings found it between, and once when it reads as a line
again or stands no more. A node reads this file several times a
minute and its log is kept only so long, so one line alone is in
time gone from it while the fault stands, and an hour leaves a day's
log two dozen at most. Each process counts for itself, so a command
run anew says a fault once a run. A node that orders a carry to this
machine
copies the line to the session it tells (A Node Tells a Session to
Carry Itself). The program that empties a machine reads the line too:
where
it is a JSON object whose `wants` is `true`, the machine's harness
lays again, where a carried session lands, what that session has
standing to the person; a line that is no such object, one whose
`wants` is any other value among them, is a machine that lays none
again, and a session with something standing to the person is not
moved onto it.
Where true, `takes_carries` says a worker takes carried sessions, as
one made to take load off the person's machines does: a carry to a
worker that doesn't say so is refused (Carrying a Quest), and one of
the person's own machines takes carries either way. A carry counts a
machine in the cloud as one of the person's own, though it declares
`costs_money`, where no provider's link lent it, it reaches no
guarded network, and its `leaves_at`, or its make's end, is more than 30
days out (Carrying a Quest).
Where true, `starts_carried` says a carried session starts on a
machine a provider's link lent, a worker machine included: its launcher
makes a carry's arrival a session, so whoever sets what the machine
declares says it only together with a launcher that does. A carry to
a lent machine that doesn't say so is refused (Carrying a Quest); a
build before the word reads none and says none, and one of the
person's own machines needs none. Said in any shape but `true`, it
is read as not said, with all else the machine declares.
Where true, `takes_bulk` says the machine's node takes a bulk stream
(The Bulk Road): the build its link keys run lands the parts of a
carried session's scratch, so whoever sets what the machine declares
says it only of such a build. A node reads it of the machine it would
carry a session to, in that machine's own record, before a scratch
is packed in parts for it; a machine that doesn't say so, and one
nothing is known of, takes none. Said in any shape but `true`, it is
read as not said, with all else the machine declares; a node from
before this reads none and says none.
Where given, `proves_surfaces` says what this machine's node proves
a surface by (`"Sprout"`'s `surface`, below), as `{"unit":
"background.slice/agents.service", "program":
"/etc/profiles/per-user/wren/bin/agents"}`. `unit` is the unit the
one program whose word of a surface is taken runs in, as the path
below the person's service manager, whole. On a Mac it is the label
launchd starts the program under. `program` is that
program, a whole path, which may be a link only the system writes:
the node reads where it leads at each proof, so a switch that moves
the program moves nothing declared. Said in any other shape, with a
unit that is empty or opens with a slash, with a program that is no
whole path, or with either longer than 255 bytes or holding a
character a log line writes as an escape (a control character, a
line or paragraph separator, a format character), it declares none
and spoils nothing else; a build from before the word reads none and
says none.
Where given, `proves_keys` says which program's word this machine's
node takes that the person's keys went to a cell (`"Keyed"`, The
Person's Marks), as `{"program":
"/etc/profiles/per-user/wren/bin/portal"}`. `program` is the
program that hands their keys on to a cell's terminal, a whole
path, which may be a link only the system writes: the node reads
where it leads at each proof. It names no unit, since that program
runs in the scope of whatever terminal the person opened it in.
Said in any other shape, or with a program that is no whole path,
longer than 255 bytes or holding a character a log line writes as
an escape, it declares none and spoils nothing else, and the node
then takes that word from nobody; a build from before the word
reads none and says none.
Where given, `leaves_by` names the one unit whose asking carries a
session off this machine to a machine made for agents (Carrying a
Quest), as `"session-mover.service"`: the unit's own name, the last
part of its path below the person's service manager. Said in any
other shape, as a path, empty, longer than 128 bytes, or holding a
space or a character a log line writes as an escape, it names none
and spoils nothing else; a build from before the word reads none and
says none.
Where given, `programs` names the accounts this machine's programs
that are no session run as, and the labels each alone says under, as
`[{"account": 1003, "labels": ["run-placer"]}]`: the account by the
number the kernel names a connecting process by, each label 1 to 32
of `a` to `z`, `0` to `9` and `-`, sixteen rows at most and
sixty-four labels a row, two rows of one account giving it the
labels of both. The worker socket answers a process of such an
account two asks alone (The Worker Socket), and the node's own
socket says no line under a label a row names. The node reads it
only from a declaration sealed as for `runs`, at each such
connection and each such line. A row is left out, and the others
stand, where it names the node's own account, which says at the
node's own socket, or the account the worker socket answers the
sessions of, since no session says as a program; where it holds a
key other than `account` and `labels`; and where its account is no
number or its labels no list. A label that is none is left out of
its row alone, one two accounts name is left out of both, and rows
and labels past those bounds are left out. The node's log says each
once for what it holds, and again when that changes, as `the
accounts that programs run as, as this machine declares them:` and
why.
A node from before the word reads none and says none, and a
machine that declares none answers as such a node does.
Where true, `arrives_fenced` says the launcher a worker machine declares
for its fence makes a carry's arrival a session where a worker machine
beside asks it, as an agent's start in that fence, so whoever sets what
the machine declares says it only together with a launcher that does. A
worker machine's node carries no session to one beside that doesn't say
so (Carrying a Quest); a build before the word reads none and says
none. Said in any shape but `true`, it is read as not said, with all
else the machine declares.
Where true, `kept` says a machine is never software's to drain or
stop, as the machine a realm's builds are signed on, or one holding
work no other machine can take: what weighs whether the machines that
cost money pack (`mycelium balance`) weighs it as any other, never
names it the one to go, and names it in its `kept`. A machine that
runs within another isn't weighed, so its word keeps nothing, which
its node's log says: its host is kept by the host's own word. A
machine that says nothing of it isn't kept, and one that says it in
any shape but `false` or `null` is, so a word a later build wrote
keeps it no less; a shape that is neither `true` nor those is said on
its node's log each time it is read. It is the machine's own word and
crosses to the weighing typed, so its own node, each link's end it
passes and the command that weighs must each be a build that reads
it, and one built before the word drops it unsaid: the weighing's
`kept` names each machine weighed whose word arrived. That weighing is
its one reader: a node still lets a machine it made go at its `until`,
or a worker machine once it has stood empty, kept or not.
Where given, `fence` says the fences an agent session runs in there, by
kind (`none`, `fence` or `strict`), each with the doors it opens:
`{"strict": {"builders": [...], "forges": [...], "secrets": [...]}}`,
each door by the name the machine's configuration gives it, and with
`runs`, the words that start a command as that fence runs its
sessions, such as its launcher and the fence's rules. With
`runs_beside`, it says the words a command a worker machine beside asked
goes through in that fence, held to all `runs` is, so its launcher is
told of every such run and refuses what no worker machine beside starts,
a session of the realm's agent among them. Such a run is always strictly
fenced, so only the strict fence's `runs_beside` is read. A machine
saying none puts such a run through `runs`; one whose `runs_beside`
is unfit, an empty list among them, refuses the run, naming those
words, and never puts it through `runs`; one whose `runs_beside`
isn't a list of words spoils its fences as misshapen `runs` do, and
so refuses it as well. A machine is still weighed for such a run by
its `runs`, so those are to be fit as well. With `runs_beside_cores`
beside `runs_beside`, it says what opens the one word such a launcher
takes for a run's cores, as `"--cores="`. A run a worker machine
beside asked that says the cores it needs is started with that word
and their number, as `--cores=4`, first after `runs_beside`'s words
and ahead of the run's command. One that says none is started with
no such word, so its launcher counts it as it does a run it is told
nothing of. `runs_beside_cores` is two hyphens, then lowercase
letters and hyphens, and may end in `=`; anything else spoils its
fences as misshapen `runs` do. A machine that says it and no
`runs_beside` has it left unread, and a node from before the word
reads past it. With `runs_stranger`, it
says the words a stranger's run goes through in that fence: a command
whose code is not the person's own (`"Run"`, below, `--stranger`).
Such a run is always strictly fenced, so only the strict fence's
`runs_stranger` is read, held to all `runs` is, and it leads where
`runs_beside` would. A machine saying none refuses such a run and
never puts it through `runs` or `runs_beside`; one whose
`runs_stranger` is unfit, an empty list among them, refuses it naming
those words. A machine says the word of itself only where its own
launcher takes those words, and only of its strict fence, so a
machine that says it would run one. With
`accepts`, `{"<machine>": {"secrets": [...]}}`, it names the doors
another machine may open beyond these for a session in that fence
carried from here, or run or started there by an agent here, each
allowed by the person; the machine there still declares every door it opens,
so a gain is said, never hidden.
With `holds_no_agent` true, it says that no session of the realm's
agent starts in that fence there, though a command runs in it, as on
a machine whose sessions have no sandbox so tight. Its node then
refuses a held start of the agent in that fence, in one line and
before anything begins, as `<machine> can't start this held session
strictly fenced: it declares that no agent's session starts in that
fence there, ...`: its launcher would refuse it only in the held
window, which a start from another machine never reads. One the
machine raised to that fence from none is refused as `unfenced`,
saying it raised it, as its other refusals past that raise are. The
agent is the program its `agents` names for the realm, or `pi`, by
its file name whatever path names it, as the command's first word
after at most `env` and the variables set before it, or so in the
script `sh -c` runs, past an `exec` there, whatever its arguments,
and no other shape a script may take; a sprout's command; and a
carried session's arrival, though not the arrival of a quest's own
trees, which starts no session. It is told this wide since telling
one only refuses. Any other command held in that
fence, and every run in it, starts as before, and a node from before
the word reads none and starts the agent as it did. A declaration
that can't be read refuses nothing so: the launcher holds the fence.
Placement elsewhere doesn't yet pass such a machine over, so the
start is refused there rather than sent on; a carry is refused
before any session is told to carry (Carrying A Quest).
A node says a
fence's `runs` in its `Machine` only where its own launcher takes them
(below), and none where it refuses them, so another machine judges it
as a run there is judged. A fence
missing a door, or of a kind this build doesn't know, is read as no
fence, spoiling nothing else declared; a carry a node tells
lands only where it says one (A Node Tells a Session to Carry
Itself). Only
the machine's own built configuration writes it, as
`~/.config/mycelium/declared.json` (or under `XDG_CONFIG_HOME`), and
the machine enforces its own taints. A node started with
`--declared <file>` reads that file instead, for everything it and the
links in its process say and run, and never the account's own, which
anything running as the account could rewrite. Where the node reads
what its file declares, but for the readings named below, it asks the
file on a thread of its own and waits on it 5 seconds at most. A
reading that hasn't answered by then, as of a file on a mount
that has stopped answering, is given up on, and until its file answers
the node reads what it last gave, or reads it as declaring nothing
where it gave nothing yet, starting no second reading and waiting on
none, so one reading waits 5 seconds for each silence. Its log says
so, as `what <file> declares had no answer within 5 s, so it is read
as it last was until its file answers` or `what <file> declares
had no answer within 5 s and no reading of it is kept, so it is read
as declaring nothing until its file answers`; each hour again, as
`what <file> declares has had no answer for <n> min, as <n> readings
since this was last said found too` (`1 reading` of one); and once
the file answers, as
`what <file> declares is read again: its file, asked <n> s ago, has
answered`; what answered is kept, and the file is read anew, since
what answered was asked before the silence, so a file that answers
past 5 seconds each time is read, and holds a reader 5 seconds at each
reading begun of it. While one reader waits its 5 seconds a reader on
another thread waits behind it. A reading whose thread ends giving
nothing is said
as `the reading of what <file> declares ended with no answer, so what
was last read of it stands`, and a machine that can start no thread
reads on the thread that asks, said as `no thread could be started to
read what <file> declares (<why>), so the thread that asks reads it`.
The words a fence's launcher is run by and an act's words are taken
only where the file is sealed, and they go by that reading too: it
walks the way to the file before it reads it and again after, on its
own thread, and looks where the first word of each fence's `runs` and
`runs_beside`, its launcher's program, leads. Each asker judges both
walks for the accounts it trusts, so the seal, the words and where the
program leads are of one reading, the file read between two looks at
the way to it, and none is waited on past those 5 seconds. While the
file is silent they are taken of what it last gave, a launcher's
program where that reading found it to lead whatever its disk holds
since. Where it gave nothing yet they are refused, the why
`its file has given no answer, and no reading of it is kept`, since
nothing says the file is sealed, though the log's line of that silence
still says the file is read as declaring nothing. A sprout asked at the
node's own socket takes a file that gave nothing yet as not known too,
and never as declaring nothing: an agent's is refused and the person's
is said in the log, as told where a `"Sprout"` is judged. Each walk
ends at an entry others than its owner may write; past one that only
some accounts would trust it goes on, looking at what the path names
and reading no file. So a node's start, and its measuring of its
machine each minute and at each reading of its realm's machines, which
asks of each fence the machine was last read to declare whether its
launcher would be taken, wait 5 seconds at most on a file whose mount
has gone silent. Not read so, and so still waited on by the thread that
asks for as long as the file is silent, is a take's judging of this
machine; and a node's start walks the seal of the kit it was given,
which is another file, on the thread that starts it.
An end of a link another
machine dialled runs apart from the node, so it asks the node for
`Machine` and says that; while no node answers within 5 seconds, it
says only what it measures, with nothing declared. It is `null` where
nothing is declared, or where the file isn't in this shape, which the
node logs. The end hearing it keeps what the machine last declared
over that link while it declares nothing, for 10 minutes at most, so
a node restarting or slow to answer leaves its machine's ground as it
was; past that, the machine reads as declaring nothing. A declaration
said again replaces it at once. Where the node did answer, declaring
nothing, or an end reading its declaration's file itself found it
declares nothing or couldn't read it, the end says
`declares_nothing: true` (left out when false),
and the end hearing it drops what was declared before at once, so only
a silence is kept through. While a declaration is kept, the machine is
still withheld the quests above those shared with it, as one declaring
nothing is.

A node that hears a machine's `declared` holds it to what it holds
`updated` and `taken` to: one that is or holds an object keyed by
`$serde_json::private::RawValue`, or whose lists and objects lie
more than 64 deep, is read as none declared, and its record is kept.
A record says what its machine declares again, each name and each
probe of a kind the node doesn't know as it was said, so such a word
said again fails a reader that takes an answer with the library's own
reader of a value, or lies too deep for any reader of the answer,
and costs that reader every machine the answer holds. What it costs
a machine that says such a word, where a node hears it over a link:
it reads as a silence does, so what it last declared stands for 10
minutes; past them no carry lands on it, since its `carry_takes` is
gone, what it refuses or would rather not take lapses, so work may
be placed on one that said never, one that said it is kept may be
named to go, what it said it costs and how many sessions it takes
at the most are unknown, and it reads as no worker. Where the end of
the machine's own link reads the word off its node's answer, that
end says `declares_nothing: true`, so nothing stands for 10 minutes
and all of that holds at once, and that end tells no log of it.
The log of a node that hears the word itself over a link is told,
as of any key read so (below). A `declared` in
any other shape the node doesn't read costs its record where it is
first heard, so no node says it again.

Its `reached` says whether each probed network answered, by name. The
node tries each probe every 30 seconds, giving each 3 to answer (a
command still running then is killed), and writes the round to
`reached.json` beside its sockets, where each end of a link on the
machine reads it; a record older than 90 seconds says nothing, so a
network is unknown rather than stale while no node probes. A node
that hears a machine's `reached` keeps each network said with
`true` or `false`, the first 64 by name, each named in 64 bytes at
most, and reads without the rest, a network under
`$serde_json::private::RawValue` among them: a record says what its
machine reaches again, and a reader that takes an answer with the
library's own reader of a value fails on an object that opens with
that name. A network left out is unknown, never one that didn't
answer. A word that is no object, or that holds a word past reading,
is none said. Neither costs the record anything else, and the node's
log is told, of a word that is no object by its shape alone and of
what is left out by which of these it was: a network under that
name, one named in more than 64 bytes, one with no `true` or
`false`, or more than 64.

Where a node hears a machine's record over a link and reads a key of
it as none said, or without a part of it, the end of that link tells
its log: one line of a machine in 10 minutes, naming the machine as
its link knows it, the machine that reads, and such keys since its
last line, and never a word the machine said. The line names the
keys in the order it read them for as long as it stays within 384
bytes, the first whatever it takes, and says of the rest only how
many they are, as `and 15 more`: a key so counted is named in no
later line unless it is read so again. Where each of the two
machines is named in 64 bytes or fewer, the line and its newline are
so one write of fewer than the 512 bytes a pipe keeps whole on
every system. The keys are
`accelerators`, `agents_slice`, `attended`,
`beside`, `booted`, `built_from`, `carried_unwhole`, `declared`,
`disk_band`,
`disk_uses`,
`emptied_by`, `health`,
`held_for`, `here_mark`, `keeps_unattended`, `lay`, `made_by`, `node`,
`reached`, `runs_listed`,
`starts_under`, `state`, `stops_and_starts`, `taken`,
`takes_hyph`, `talked`,
`unlike`, `unplaced`, `updated`, `waited` and `work_disk`: each where
its word says something and
is in a shape the node doesn't read or is past reading;
`accelerators` and `reached` where a part is left out too,
`declared` where a rule of its `needs_in` or `prefers_in` is, and
`talked` where it names some talk and no count of it is read. A key
said as `null` says nothing and is named in no machine's line;
`reached`, `stops_and_starts` and `work_disk` said so are still told
of by their shape. The line ends on what to do: where the two
builds differ, update the older. A key is noted between two
machines of one build too, as for a word past reading or a part
left out for a bound, and nothing is to be updated then. 64 machines
are told of at
once, and one more is told nothing of until one of those has had no
line for 10 minutes. The end of a link the node dialled tells the
node's own log, by one list for the whole node. The end of a link
that came in is a process of its own: its line goes to the log of
the machine that dialled it, behind `link to` and the way that
machine dialled it by, a login and an address or a provider's
place, which need not be the name the line itself gives the machine
that reads; its list is that link's alone, so a machine is told of
once as each link is made and once in 10 minutes after. What the
dialling machine's node says there is the line again behind `link
to`, that way and a colon, one write of 512 bytes at the most where
the way is said in 117 bytes or fewer. The keys
ride a record in memory alone: no record says them, and a record
read anywhere else, as by a program that asks its node or by the
end of a machine's own link as it reads its node's answer, tells no
log.

Its `links` names the machines that tell it their sessions themselves
and are in reach of it now: each whose own word of a living session
its store holds, but the machine told, 256 at most, in the order of
their names, left out when there are none. Only a link's end says it,
and only one whose node tells no stubs, as a worker's doesn't; an end
of a node that tells stubs says to a worker alone, of the machines
that worker said it links, each its own links reach too, so the
worker tells it of no session it hears of itself (Stubs), and names
no machine the worker didn't, held as named for 20 seconds through a
drop of the node's own link with one. It says
its machine again at once as they move, as last measured, since the
next minute's `Machine` would leave a minute in which the node that
tells it stubs told it of a machine it links. One that leaves them
while this machine's own link with it stands is named still for 20
seconds, the time an end is held, and said gone at the first look
after, a look coming a second on: a session that ends and is said
again within that, as an older end's is, moved them twice, and the
node that tells stubs sent a stub of it and ended the stub for each
return. A link stands where one was let in and none has dropped
since, and no session of its machine is held out of reach. One whose
link drops is said gone within a look, whether or not a presence is
still held through it, since for as long as it is named the node that
tells stubs tells this machine none of its sessions. A link that ends
marking no drop, as one killed outright or stopped with its node
does, is known gone by a session held through it, marked out of
reach; where none was left, its machine is named until the 20
seconds are up. At the 256, a machine found comes before one named
still.
Nothing is held in the store for this: the session's end is carried
out as it comes. The end hearing it bounds them: it keeps the first
256 that are a machine's name as a way's is, of letters, digits, `-`,
`_` and `@`, with the machine's record, and drops the rest, saying so
once in its log for as long as the link stands.

Its `stands` names the machines whose own link with it stood as it
was measured, with a session or none, where `links` names those alone
that tell it of a living session: each machine it keeps a record of
whose link was let in with no drop marked since, and was marked
standing, or let in, within the five minutes before, but the machine
told, 256 at most, in the order of their names, left out when there
are none. A link that stands is marked so each minute, as of when its
other end was last heard, and one killed outright marks no drop, so
its machine is named for five minutes more and then no longer. An end
that spends longer than that in one act of a share marks nothing
through it, so the machine it links goes unnamed until the act ends.
A mark more than a minute ahead of the machine's clock names none,
nor does one that can't be read. No machine is named whose link was
let in on its hello's word alone: one a key proved to its name, or
that this machine's dial holds to the first name said over it, is,
and any other end says whatever name it chooses. Such a link is marked
before it is let in, so none is let in whose mark can't be kept, and a
later link held to the name reads as let in since. Only a link's end
says `stands`, one whose node tells no link of the sessions living
through its others, and only to the end that made its machine, as its
hello's `releases` is weighed (A Link): any other end is told none. It
is read each time the end measures its machine: each minute, each
minute of a share's act, and as its health moves. Said again as its
`links` move, the word is the last reading, so a `Machine` names what
stood as of its `measured_at`, and a worker machine whose links drop and
return by turns reads its marks no more often for it. It is the
machine's own word of its own links. The end hearing it bounds it as
`links` is, and for both keeps no name longer than 255 bytes, the rest
dropped and said so once in the log for as long as the link stands. It
keeps the names with the machine's record while its link with that
machine stands and no longer: they go as the link drops, and a link let
in again reads none until its end says its machine anew. The machine
that made both may let its own link with a worker machine named so rest;
nothing else is read of that machine by it: no session, no readiness and
no machine's facts.

`"Machines"` gives each other machine as its own end of a link last
said it, about once a minute.

`"Builders"` gives the builders this machine sends Nix builds to, which
are no machines of the realm: no session runs on one, and none is in
`"Machines"`, a placement or an offer. The node reads them from Nix
machines files, given as `--builders NAME=PATH` for builders it may
dial and `--lent-builders NAME=PATH` for lent ones it never dials, each
name saying what the file is, such as `standing` or `lent`. Each file is
read whole when its folder changes and once a minute, and one not there
holds nothing; one it can't read is a source `builders NAME` refused in
`health`. A builder is the host of a line's `ssh://` or `ssh-ng://` uri,
in lower case with a last dot and a trailing `.local` dropped, as its
`name`, or `address-` and a number for a host given as an address, which
is never served; a builder several files name is one, its facts from
the first file given that names it, dialled files before lent ones.
One any lent file names is lent, and stays so while the node runs. It
says its `systems`, `jobs`, `speed`, `supported` and `mandatory`
features, the `lines` naming it, whether it is `lent`, its `state`, why
where it says (`said`) and `heard_at`.
No key path, host key or uri query is ever kept or served.

A builder it may dial is heard at most every five minutes: `ssh -G`
resolves its host and port without the network, and it is `answering`
when that port sends an `SSH-` greeting within 3 seconds, never a login
or a build, and otherwise `not answering`. One reached through a jump
host or a proxy command is `unknown` and never dialled, so nothing is
woken, and the jump host isn't named. A builder dialled isn't dialled
again within five minutes, whatever its files say meanwhile. A lent
builder costs while it runs and idles off, so is never dialled: its
lender's health file says how it stands, at the path `--lent-health`
gives with `{host}` for its host, such as `/run/{host}/health.json`, a
JSON object of `at` (seconds since the epoch) and `state`. It is
`running` while that file is under two minutes old and its state isn't
`none`, `not running` otherwise, and `unknown` with no file to read;
neither the file's path nor why it couldn't be read is served. A lent
builder another file names too goes by its lent line's host. A builder
not yet heard is `unheard`.

`"Offers"` asks each program the node was given as `--provider PROGRAM`
what it could make, all at once, as `PROGRAM offers`. The program writes
one JSON line a shape and ends within 30 seconds:
`{"shape", "facts", "costs": {"hourly", "currency"}, "lasts"}`. The
`shape` is the program's own name for it; `facts` says what such a
machine would be, in a machine's own words (`system` such as `linux`,
`arch` such as `x86_64`, `cores`, `memory`, `disk` and `declared`),
and anything left out is unknown; the
hourly cost is a decimal written out, such as `"0.12"`, in a
three-letter currency; `lasts` is the longest one lives, in seconds,
where its provider fixes it. Each offer comes back with the `provider`
that offered it, and a program that couldn't say is in `unanswered`
with why, rather than taken as offering nothing. Beside them, `needs`
lists the needs without a value this node places a `"Sprout"` by,
`["cloud"]`, so a client offers cloud work only where a node says it;
a node from before says none, and drops a sprout's `needs` unsaid,
where a node that says them refuses a sprout field it doesn't know.
An offer is the
provider's promise, never a fact about a machine: it only decides
whether one is worth making, and once made, the machine's own node says
what it is.

No request asks a program what it rents: the command does, of each
program it is given as `balance --provider PROGRAM`, once an hour by
the unit of the machine that asks its providers, as `PROGRAM list`.
The program writes one JSON line a machine it rents, whoever made it,
and ends within 60 seconds: `{"machine", "state", "asker"}`, among
whatever else it says of a machine in its own words, which is passed
over. The `machine` is the name its node says for itself; a `state`
of `stopped` is a machine that rents its disks and no cores, and any
other is read as running, since one being made or on its way down is
paid for as one that runs; `asker` is who asked for it, where the
program can say. A program that can't say every machine fails and
says none, since a list cut short would read as machines gone. One
that writes more than four mebibytes, or names a machine by what is
no machine's name (letters, digits, dashes, dots and underscores, 64
bytes at most), is read as having failed, and an `asker` longer than
a name may be is cut to that. What
it lists is laid against three lists the machine keeps: the makes its
book holds that no release let go, of every realm's node there; the
machines named for agents beside that book; and the machines its
node answers `"Machines"` with. A machine that runs and that none of
them names is `running_on_no_list`, with the time it was first read
so; one that runs and that a list names, which the node holds stopped
or out of reach or doesn't list, is `running_unlinked`; a stopped one
no list names is `stopped_on_no_list`; and one the node holds as
running that a program lists as stopped, or that a make holds and no
program lists, is `listed_not_running`. Beside them stand
`provider_running`, how many the programs list as running, and
`book_running`, how many of the machines a program lists or a make
holds the node holds as running. It is kept whole as `unlisted.json`
in the state folder's `balance`, and each read of the balance after,
now or over hours, says it last, as `unlisted` in its JSON line, with
the sentence that says it (`said`), whether it was read more than an
hour and a half ago (`old`) and, for each machine two hours on no
list, a `findings` line for whoever tells it. Beside a machine on no
list the sentence says who asked for it, or `no asker said` where the
program names none, and its finding says the same. It stops and
releases nothing.

A node armed to start stopped machines by a mark asks its one program
`PROGRAM list --mark WORD`, told who asks in `MYCELIUM_ASKER` as a
`start` is. The program writes the same line of each of the places
that bear the mark and of no other machine, and ends within 30
seconds. The node reads `machine`, `place`, the word a `start` of it
takes, `state` as above and, of a stopped one, `stopped_since`, the
time it last stopped. The program says only places it would start for
that asker: the mark says who labelled a machine, never who made it.
A machine that bears the mark and that it wouldn't start is passed
over: the program writes no line of it, names it on its error output
with why, a line each, and ends well all the same, so one stray mark
stops no start of the places that hold. The node counts and starts
nothing by a machine so passed over, and its log says those lines
once for as long as they stand. A line that is no such place, a name
that is no machine's and a machine said twice are each read as the
program having failed, since the node counts from this one answer how
many machines stand started by the mark.

`"Place"` asks which of those machines work should go to. The work says
its `needs` and `prefers`, each one of `{"machine": name}`,
`{"system": "linux"}`, `{"arch": "x86_64"}`, `{"reach": network}`,
`{"accelerator": "gpu"}`, `{"tool": name}`, `{"cores": count}`,
`{"memory": gib}`, `{"other": name}`, `"cloud"`, `"trees"` or
`"keeps_unattended"`,
the earliest preference most wanted (a machine is a cloud one where it
declares it `costs_money`, as an offer does, and cuts trees where it
declares `trees`; a machine reaches a network it
declares in `reach`, or one it probes while its probe last answered,
and lacks one whose probe didn't; it has a tool its `kit` lists, lacks
one its kit doesn't, and
hasn't said one where it says no kit, nor has a machine not yet made;
it has `cores`, a count of one or more, where that many of its cores
are free, as below, and `memory`, a count of GiB of one or more,
where that much of its memory is, as below; it is `other` where it is
any machine but the one
named, which no machine not yet made is shown to be, so none is made
for it, and that need is met where the work is placed and never asked
of the machine chosen; it is `keeps_unattended` where its record says
so, hasn't said so where it doesn't, and that need is the placing
node's own, as below, met where the work is placed and never asked of
the machine chosen, and read as met by a machine not yet made); the
keys of the taints it `tolerates`; whether it `may_wait` for a machine
out of reach; how long it `lasts`, as an ISO 8601 duration such as
`PT2H` (`2h` reads too); and, where its asker says, the `fence` a
session started for it runs in, `{"kind", "from"}`. Its `kind` is
`fence` or `strict`, never `none`. Its `from` is `spawn` (the spawn
that asked), `quest` (the quest's README) or `default` (the harness's
own choice, said for the record). A declaration naming any other kind
is passed over, as an older node passes over the field, rather than
refusing the ask; one naming any other source, or none, keeps its
kind. One that can't be read at all, as a number past any counted,
is passed over too and costs the ask nothing else.
The
`from` is the asker's own word, which the node doesn't check, and it
moves nothing. A declared fence raises an agent's fence when it is
stricter than the node's judgement of the asker, and never lowers it,
whatever declared it: the node can't tell the harness's start from one
an agent asks itself, so a session started below a strict one runs
strict. It moves only a start's judgement: a `Place` that starts
nothing and a `Run` are judged without it, and a start relayed from
another machine is judged by its link's end, its declaration raising
that judgement but not kept there, though a Mac whose node says
`fences_held` starts one relayed as the person's within the launcher of
the fence it declares (see The Socket). The person's work is judged as
before, and
each start keeps what it declared in its line in the book, as
`declared`. A node older than the field ignores it, judging as before.

Work naming `{"cores": count}` is placed by the heavy runs each
machine's queue has in hand (its room's `in_hand`, above). A machine's
cores are those it declares work may use (`declared.cores`), else
those it shows. Its cores busy are the share `cpu.busy` of those it
shows, counted whole and one below none read as none; a machine that
declares its cores counts no cores busy, its share being its host's.
On a machine that costs money, counts them, none busy too, and isn't
lent whole, taken are those busy and those its runs waiting said, one
at the least while a run is in hand. It has the cores where taken and
asked are no more than its cores, fewer are busy than half of them
rounded down (five sixths for an ask of one, and one at the least),
and no run waits there unless one core is asked, as its door lets a
run in by its load. On any other, taken are the greater of what its
runs in hand said and its cores busy, summed where a run running said
no cores, and it has the cores where taken and asked are no more than
its cores. A machine's own queue has the last word: a run placed by
this may be turned away there.

A machine hasn't said where it says no cores; where its room says no
runs in hand, or wasn't said within three minutes of now, before or
after, so a room dated further ahead than that is no more heard than
one as far behind; where a run running said no cores and the machine
counts no cores busy, as one does that declares its cores, says no
share, or says one measured more than three minutes from now or at no
time it says; or where a run waiting said none, or its harness doesn't
say what those waiting said. Needed, the work is kept off a machine
that hasn't said; preferred, it goes first to a machine known to have
the cores, and otherwise where it would with none named, a machine
known to lack them ranking with one that hasn't said. A machine out of
reach or stopped is passed for that alone, whatever its room last said
of its cores, so work that may wait still waits for it, unless no
return gives it them: it hasn't said where it says no cores or its
room last said no runs in hand, whatever count is asked, and otherwise
lacks a count past all its cores. No machine is made for cores: an
offer hasn't said, since the machine made of it says no runs in hand.
A count of none, or one that is no whole number, is refused as it is
read by the node, and `--need cores=` refuses one written in anything
but digits. The need is met where the work is placed and never asked
of the machine chosen, whose node may be too old to read it. That
machine is told the number beside the run's work instead, as `cores`
on the run its link carries ([A Link](a-link.md#a-link)), which a
`"Run"` may say for itself and a node from before the word reads
past; the machine weighs nothing by it, and tells it only to the
launcher that the run of a worker machine beside goes through
(`runs_beside_cores`, above). Cores are
a run's need alone: work that starts a session and names them, needed
or preferred, is refused as its node reads it, saying so, at each door
that places one, a `Start`, one relayed, one weighed ahead by `Takes`
and a `PlaceToStart`, since the runs in hand are a record a session
writes, which may move a run and never where a session starts. `Place`
still answers work naming them, and weighs it as the run of that work
is (below), since no start may name them; so an asker that starts
where `Place` tells it names none.

Work naming `{"memory": gib}` is placed by the same runs in hand, in
whole GiB of two to the thirtieth bytes. Held on a machine are the
greater of two figures, never their sum: the memory its runs in hand
said, running and waiting, and what its room uses now, its `memory`
less its room's `memory_available`. A run that said none, and every
run of a harness that says no `memory`, adds nothing to what was said:
running, it shows in what the room uses. The machine has the memory
where what is held and the GiB asked are no more than four fifths of its
memory: a fifth is kept back for what nobody says, as a machine's own
queue keeps it from a run that says its memory, whose word is still
the last. A machine hasn't said where it says no memory, or where its
room says no runs in hand or wasn't said within three minutes of now.
Everything else is as it is of cores: needed, the
work is kept off a machine that hasn't said or lacks it, and
preferred, it goes first to one known to have it; a machine out of
reach or stopped is passed for that alone unless no return gives it
the memory, where it hasn't said for saying no memory or no runs in
hand and otherwise lacks GiB past four fifths of its memory; no
machine is made for it; a count of none, or one that is no whole
number, is refused as it is read, and `--need memory=` refuses one
written in anything but digits; the need is met where the work is
placed and never asked of the machine chosen; and it is a run's need
alone, refused of work that starts a session at each door, while
`Place` weighs work naming it as the run of that work is. A node from
before the need refuses the whole request as none it knows, as it
does any need it can't read.

The runs in hand are a record's word: as old as its harness's last
write and the link that carried it, and for a record a node is told
of, as old as its heartbeat whatever the room's `said_at`. Nothing
holds the cores between the placing and the run, so the node that
places a run, and no other, counts its cores against its machine
while the run goes on and its room doesn't yet show it (its `loads`'
`cores`, below), from the placing. It ends as the run ends, as its
asker stops waiting, or as it fails to begin; once the room is said
half a minute after the placing, or three minutes where the machine
is counted by its cores busy, which show only what a run uses; or
after five minutes. Counted are the most cores the run needs, else
the most it prefers that its machine was read to have free, so a run
sent where the cores it prefers weren't counts none. Two runs placed
on one machine at one instant are forgotten together, as either
ends. Where a machine declares the share of its cores it lends to
runs while it holds sessions (`lends_with_sessions`), the rest of its
cores, the share rounded down, are read as taken too while a session
runs there, in two places: where the machine is ranked for a run that
names cores, and where such a run sent there is counted, which counts
the cores it prefers only if they were free of those as well. That
only ranks the machine: a run that needs cores is never refused for
them. A session parked there is not counted, so a machine whose
sessions are all parked is ranked as lending all. The GiB of memory a
run names are counted against its machine the same way, for as long
as on a machine counted by what its runs said (the `memory` of its
`loads`), by the same rule: the most it needs, else the most it
prefers that its machine was read to have free.

The count ranks and never refuses. A run that needs cores is kept
only off a machine whose room, by its own word, hasn't them free. Of
the machines left it goes first to one that has them free of the
cores counted there as well, the two summed: each count of cores it
needs is weighed as its first preferences are, met where the machine
has them so, and cores it prefers are met only so. Runs placed
together by one node so spread over the machines with room, rather
than all going to the last cores of one. Where no machine has the
cores free of those counted, the run still goes to one whose room
says them free, whose queue takes it or turns it away, as before
there was a count. A room may already show a run still counted, which
is then counted twice until the count ends: that sends a run to
another machine first, and keeps none from a machine. A record the
node is told of may be older than the room's `said_at`, so a run may
stop counting before its room shows it. Memory counted ranks a run
that names memory as cores counted do one that names cores, each
beside what its room says of it, and refuses none. An ask of where
places nothing and a start takes neither, so neither counts any. The
count is this node's alone, kept in memory: a run another node placed,
or one this node placed before it started again, counts only once its
room shows it. Such runs may still be sent to the same cores, whose
queue takes what fits and turns the rest away, and one turned away
and asked again at once may be sent there again unless it asks for
another machine, as `mycelium run` does (`"Run"`, below).

A machine carries the taints its configuration
declares, and while they last, `on-battery`, `memory-pressure` (past
its queue's memory limit), `cpu-pressure` (past its queue's processor
limit), `cpu-saturated` (its `room` `saturated`, or at processor
pressure 80 or more where its room doesn't say)
and `disk-filling` (its `disk_band` past `healthy`, or its
`work_disk` 63 hundredths used or more, or with under 150 GiB
`free`; work tolerating
`disk-pressure`, its key before, tolerates it too, and a node older
than the new key knows only the old one), and `room-unsaid` (its
`room` says a `lacks_unsaid`, its `why` the room's word after
`it doesn't say what a session there would lack`: a start, a
carry or an eased session goes to a machine that says what it lacks
where one will take it and lands there still where none will, so it
refuses nothing, nothing waits for it and keepers stopped on every
machine at once cost no start; a node older than the key lays none),
each
`prefer_not`, and `low-battery` (on its battery below 20%, when it is
let sleep), `disk-full` (its `disk_band`
`critically_full`, where what it starts would fail to write, or its
`work_disk` 70 hundredths used or more, where it takes no new work
until it is cleared) and
one for each thing its `room` `lacks`, its key `lacks-` and the
thing's name, as `lacks-tool-gateway` (a session started there would
fail in its first minute),
each
`never`. Work may tolerate `disk-full` by its key, as a cleanup run on
a full machine would; tolerating `disk-filling` doesn't lift it. A
machine's `work_disk` is weighed as it says it: used is what isn't
`free` of its `size`, rounded down to a hundredth, so what a
filesystem keeps for root counts as used and a disk a byte short of
a line reads under it. A machine that says none is held by its
`disk_band` alone, and one whose `disk_band` lays a key carries it
once, its `why` the guard's. A work disk past its first line
refuses nothing, since a keeper clears such a disk and a refusal
there would have a machine made for want of it: it orders its
machine after those under, as the tiers below say;
at 70 hundredths it refuses, and where every machine does, work is
`refused` at once and never `pending`, so a machine is made for it
or its asker is told. A session that stood on a machine when a boot
ended it is begun again there still, its return tolerating
`disk-full` where the work disk alone lays it. So is a session
reopened where its log lies: a start that is pi's bare resume of a
session, on the one machine it names, tolerates that key the same
way, by what the node asked holds of that machine, and says it on
the start it relays there, where that machine's own node takes a
bare resume only of a session that ended there; on its own machine
a node lets it past only for a session it holds or its record keeps
as ended there. A resume that says more is new work and tolerates
nothing of itself. A node from before
this lays neither key for a work disk. A
start that needs none of a thing a machine lacks may tolerate that taint
by its key. A run is kept off by no `lacks-` taint a room's word
laid and weighed by no `room-unsaid`, tolerating nothing: it starts
no session, and a run asked of a
worker machine beside may name no toleration. What is set aside is the
room's own word and never the key, so a `lacks-` taint a machine
declares, or is given, keeps a run off as any taint does; and what a
node keeps of a run's placement says no room's `lacks` or
`lacks_unsaid`, as the run was
judged, so deciding it again answers as the node did. An ask of
where is answered as a run only where its work names cores or
memory, as below; one that names neither is answered as a start is,
and so is refused a machine that lacks a thing. A machine stopped or out
of reach carries none of them and no `room-unsaid`, whatever its room
last said: it says nothing of
the machine once it is back, so it is no reason beside its being
away. Where a machine lacks several things each taint's `why` says how
many more, since what shows one refusal of a machine shows the first,
and each `why` says that no run is kept off, within the 120
characters a row keeps of it for eight names of 24 letters. A lone
lack's `why` names its key, as `(key lacks-delta)`, and urges
nothing, since a start told to tolerate a thing it needs would fail
in its first minute; the name is said twice there, so it is whole
to 20 letters. The
person's work is held to it as an agent's is, so where every machine's
disk is critically full a start goes to a machine made for it, or is
refused with each disk named, rather than starting where it couldn't
write. A machine qualifies when
it is in reach, leaves after the work ends (now, for work that doesn't
say how long it lasts), is what each need asks (a fact it never said
meets none), and carries no `never` taint the work doesn't tolerate.
Those rank in four tiers, each after the one before: heard and neither
over nor saturated; heard and over; heard and saturated; then unheard.
Heard, its `room` was said within three minutes either way (three of
the minutes a link carries it in); an unheard room earns no processor
or memory headroom. Over, it carries a `memory-pressure` or
`cpu-pressure` the work doesn't tolerate. Saturated, it carries a
`cpu-saturated` the work doesn't tolerate, so work starts where it runs
at once, and still goes to the roomiest where every machine is
saturated, never refused; an unheard room is never saturated, nor
passed for it. A machine whose `declared` says `kept_lively`, as
`{"cpu": 28, "memory_available": bytes, "memory_full": 3,
"io_full": 1, "io_full_from": ["agents.slice"]}` (all but `cpu` may
be left out), is one the person
works at that the others take
new work from first: within its ceiling (processor pressure
machine-wide at or under `cpu`, as its `cpu_minute` says it, or over
ten seconds where its room says none; memory pressure at or under
`memory_full`, as its `memory_full_minute` says it, where it says one;
disk pressure at or under `io_full`, as its `io_full_minute` says it,
where it says one; and as much memory available as it keeps) and its
queue's
limits, it ranks after every other heard machine with room and before
those over a limit, since a machine over is swamped while one within
its ceiling is light by the ceiling's own measure; within its ceiling
but over a limit of its queue's, after those over too and before those
saturated; saturated, or past its ceiling, where it carries
`kept-lively`, `prefer_not`, and ranks over, it goes after every other
heard machine. Unheard, it ranks with the
unheard. It refuses no work, so where nothing else takes a start it
still does, and a start placed on it heard is past room, as the cloud's
paragraph below says, so the person's start goes to a cloud machine
with room before it. Work tolerating `kept-lively` ranks it as any
machine. Each part of a ceiling is read on its own, and one in
another shape is read as strictly as it can bear, said on the node's
log, never loosening the ceiling or spoiling another part: a number
not whole is rounded the strict way (a percent down, `memory_available`
up), and words or a number out of range, as a percent past 100, read as
the strictest (0
percent, or every byte); a missing `cpu` reads as 0, and a ceiling
that isn't an object of parts is held whole at the strictest, so
`kept_lively` is left out, or `null`, to keep none. A percent past
100, as 100.5, reads as 0 rather than 100, which would turn its part
off. A ceiling held whole is one its machine is always past, and a
part read strictly is past once its pressure is above it (above 0
percent, or for `memory_available` always), so where its node eases
it, it carries work off as from any ceiling it is past. A part name
this build doesn't read holds nothing and is said on the log. Each
line names the file that declared the ceiling; a ceiling heard from
another machine is read without a word, as its own node says it. The
log quotes at most 120 characters of what was declared, after
escaping. A node older than the field ranks it as any machine, and
one older than a part holds the machine to the rest of its ceiling,
so in a realm of mixed builds each part holds only for work begun on
a node that reads it. A part's shape widens only once every node
reads the wider one: a node of this build or later reading only the
narrower reads the wider part strictly, so the machine is past it as
above, while an older node reads it as its own build did. A machine
carrying the taint `cordoned`, `prefer_not`, is one being emptied,
or one its maker's node means to empty once it has no heavy run in
hand.
Besides weighing as any such taint does, the key orders machines
ahead of headroom: of machines ranked alike by all above, meeting the
same preferences and with kits as new, one cordoned goes after every
one that isn't, however idle it is and however loaded they are within
their room. It yields to all that is ordered before headroom, so that
emptying a machine leaves no work worse placed by any of it: a
cordoned machine heard with room still takes work before one kept
lively, over a limit, saturated or unheard does, takes a run whose
cores are free only there, takes work preferring what only it has,
and takes work that weighs kits where its kit is the newest. It
yields to
nothing else: a machine heard with room that would rather not by
another key, as one on its battery, goes before it. It refuses no
work, so work only it fits goes to it, placed and not past room, and
no machine is made for the taint; said as `never`, the key refuses as
any taint does. Work asked on a cloud machine that says it so, naming
no machine, is held to the cloud machines in place of that one, which
refuses it among them: pinned there it would be refused, so it lands
on another by the order above and never on the person's own, and is
refused only where no other cloud machine takes it. A worker that
costs nothing keeps what is asked on it while it is emptied, since
what was lent with it may be reached from no cloud machine. Work
tolerating `cordoned` ranks it as any machine and stays where it was
asked.
The mark is advice to placement and no guard. A machine says it of
itself among what it declares, its maker's marks give it on the
node that holds them and no other, or its maker's node, or the
node it names as its emptier, says that
it cordons it (`cordons` of `stops_and_starts`, above) and each
node that believes that word gives it; so two nodes may order one
machine differently, and the machine's own node, which reads no
such word of itself, orders it as any. It holds nothing against a
machine that misreports its kit, reach or room; and whoever may
write what a machine declares of itself, the marks its maker's
node holds for it, or the record of the machine it names as its
maker or as its emptier, turns new work from that machine while
others fit, and
eased sessions from it whether others fit or not. A maker's mark
has no
time of its own to lapse at. One a make's line gives is held while
its machine is booked: a node started again reads it again from
its book of makes, and it goes when the machine is let go. One
`--via-marks` gives stands for as long as the node runs with that
word. A node from before this, started with
`--cordon FILE`, read the mark from a file that `mycelium pack`
kept; this one has neither and refuses a line naming
either at its parser, ending 64, so the flag leaves a unit before
this build is taken.
The placement log's judgement of such a machine carries
`"cordoned": true`, left out otherwise, and hindsight counts work kept
from it for a machine that isn't cordoned as neither a herd nor a
regret. A node older than the key only weighs it, so it orders only
work placed by a node that reads it.
A node that made a machine tells the session its make was booked
for of each taint that machine declares of itself as `prefer_not`,
the key `cordoned` aside: once as the machine comes to declare the
key and once more as it stops declaring it. It tells in a finding
from `mycelium@<machine>` to that session, one finding a session at
each minute's look, of 20 taints at most, the rest told at a later
look, and of 16 taints one machine declares at once at most, the
rest told as those go, which the log says once.
It opens `A taint changed on a machine this node made for you:`,
or with their number where there are more, and a line of it names
the machine, the key and, of one that came, its `why`, each of the
machine's own words on one line and between quotes, as `tern
declares that it would rather not take work, by its taint
"no-nix-cache": "it holds no credential"` and `tern has stopped
declaring that it would rather not take work by its taint
"no-nix-cache"`. A key told of that the machine comes to declare as
`never` is told as `tern now declares that it refuses work by its
taint "no-nix-cache", where it declared that it would rather not
take work: "it holds no credential"`, and is not told of after that.
What it told it keeps in `rather-not-told-<realm>.jsonl` beside
`starts.jsonl`, a line a taint, `{"machine", "place", "key"}`, so a
node started again tells of nothing that hasn't changed. It reads
the file once, as it starts, and holds what it told in memory; it
writes the file whole as what it holds changes, and a look that
finds nothing changed opens no file.
A taint told of stands until its machine is let go: a made machine
that isn't booked, as each is while a node started again books the
makes its book holds and while a provider has it stopped, is let go
only once the book holds no make of its name: booked again at its
place, it is the machine that was told of. A machine let go is said
to have stopped declaring nothing.
A machine made again under a name, at another place, is told of as
its own, by what it says itself: a line `{"machine", "measured_at"}`
names, by when it was measured, the record an earlier machine left
under that name, which is passed over until the machine made after
it says its own.
A finding that can't be sent is sent at a later look, and the file
where it can't be written is written at each look until it can; the
log says each such trouble once. Where the file can't be read as the
node starts, each taint is told of once more.
A machine's record that says nothing of what it declares changes
nothing. A make booked for the person, or for no session the node
proved, names nobody to tell: the log says each such taint as it
changes, once, as `nobody is told that` and the line, with why. A
finding is laid for the address a make names whether or not a
session lives there: one started again at that address reads it.
A node from before this tells of none.
Of the machines in the first tier, heard and neither over nor
saturated, one whose `work_disk` is past its first line goes after
every one whose isn't, for work that doesn't tolerate
`disk-filling`: ahead of all that is weighed within a tier, so
whatever preferences it meets, however new its kit and whatever its
headroom. Where each machine of that tier is past the line, the one
with the most bytes of its work disk `free` takes the work, the
rest of the order telling apart two that say the same, and it is
chosen by no draw, its `chance` one: a draw would send some of a
burst to a fuller disk. Such a machine still goes before one kept
lively, over, saturated or unheard, which can't take the work as
well, and a machine that is one of those is ordered as any whatever
its work disk reads, the key a weight of its headroom. The line is
the work disk's alone: a home's disk its guard bands `filling` lays
the same key and only weighs. The placement log's judgement of a
machine ordered so carries `"work_disk_filling": true`, left out
otherwise, and hindsight counts work kept from it as neither a herd
nor a regret. A node older than this only weighs a work disk past
its line. Within a
tier, the most
preferences met goes first; then, for work that weighs kits, the
machine whose kit says it was made (`made`) latest, as the newest,
and of kits that say the same second the one this node first heard
latest;
after each of those, the one whose kit path this node first heard
latest, among kits that say nothing of when they were made;
one naming no kit after every one that does and a refused kit last;
then one not `cordoned`; then the most headroom, then by name. Work
needing `"cloud"` weighs every machine's kit, so it goes to the
newest kit's machines alone, spreading only among them. A kit counts
only of a machine with space: one in the first tier with a quarter of
its processors and of its memory spare, and fewer than four starts
this node placed there that its record doesn't yet show. A machine
without is weighed as one naming no kit, a refused kit last still,
so an older kit's machine with space goes before it, and where none
has space the most headroom decides. A start that
needs none weighs a kit among the worker machines this node holds for
agents that declare `costs_money`, whose kit says which image each was
made from, so it lands on no image left behind while a worker machine of
a newer one, ranked alike with it and meeting the same preferences,
qualifies: the tier and the preferences are weighed before the kit. A
kit that one worker machine alone carries, heard last, takes each such
start while that machine has space. A
machine that is no such worker machine, with space itself, is weighed
as the newest of the kits so weighed of those
that qualify, are ranked alike with it and meet the same
preferences, so it stands among them as it stood among all; without
space it is weighed as one naming no kit. A run that
needs no `"cloud"` weighs no kit and goes where the most room is. The
node keeps when it first heard each kit in `kits.tsv` beside
`runs.jsonl`, a line of a time and a path each, up to 1024 kits, so a
restart ties none it had heard; removing the file hears each afresh.
First heard is the node's word and not the kit's: a worker machine made
again on an older image carries a kit heard before the newer one and
stays as old as it was, but a kit of an older image first heard after a
newer one, as once the file is removed, is weighed as the newer where
neither says when it was made. A kit that says it is weighed by that and
by no hearing, and as newer than every kit that doesn't, since kits come
to say it at some change of their builder's. A `made` more than a day
past now is read as none: believed, a clock wrong where the kit was
built would rank it the newest until that date came. Nothing bounds
it behind, so kits that say the same second, as a builder laying one
count in each would have them, are told apart by first heard as kits
that say nothing are. A replay weighs
whether a kit is refused and when it says it was made, and no
hearing, so kits made the same second tie in it. Of
the first and each as good but
for headroom within 0.05 of it (`NEAR_BEST`), one is chosen at random,
so asks alike spread rather than herd. Where the first and each within
0.05 of it are worker machines this node holds for agents that declare
`costs_money`, the choice is instead among such machines as good but
for headroom that are fit to fill: the one that keeps the least and
each within 0.05 above it, so the machine chosen may be one with less
headroom than the first and its `chance` one in as many as that draw
was among. What a machine keeps is its headroom before this start with
its disk counted as empty, that is, its headroom with the half point a
disk is worth given whole, whatever its disk holds: a disk filling or
nearly full is a taint of its own, and weighed here as well it leaves
a machine nearly idle, three quarters of its disk in use, nothing to
be filled into. A machine is fit to fill while it is neither over nor
saturated, no taint it carries would rather not have the work, and it
keeps 2.0 or more (`KEEPS_WEIGHT`). It must also have a quarter or
more of its memory available (`KEEPS_PART`), spend under half its
processors, the share from which the balance says a machine takes no
more (`ROOM_PROCESSOR`), and show all but three or fewer of the
starts this node placed on it (`PACKS_AT_ONCE`). Such a machine is
paid for while it is up and stopped once it stands empty, so work
fills one and leaves another to empty. One that spends half its
processors or more refuses no work and is weighed by its headroom,
as any machine not fit to fill is. Where none of them is fit to
fill, or a machine that is none of them is within 0.05 of the first,
one is chosen as above, among those with the most, so a machine of the
person's own keeps the share of the draw it had: one of the person's
in the cloud costs money too and is never let go, so it is never
filled, and a node that holds no worker machine for agents fills
nothing. A start's decision says what a machine filled keeps in its
weights, as a `keeps` of 2.0; weights that say more than the 2.5 an
idle machine keeps fill none. A run (`"Run"`) fills nothing
either and goes among those with the most: no start is kept for a
run, so nothing would move a burst of them on from the tightest
machine, and its decision's weights say no `keeps`. A `"Place"` is
weighed as a start is, and is refused a full machine as one is, so
among machines being filled it may name a tighter one than the run of
that work goes to; but one whose work names `cores`,
needed or preferred, asks where a run would go, since a start is refused
for naming them, so it is weighed as that run is: its weights say no
`keeps`, it is refused no machine for the sessions it holds, and is
drawn among the machines the run of that work would be. The run is
weighed again as it arrives, by a draw of its own, and nothing holds the
cores between the two, so the ask says where a run would go now and
promises the run nothing. A node older than this weighs such an ask as a
start, which shows as a `full` miss, one a run is never given. A
`"PlaceToStart"` answered with another machine counts nothing until its
`"Start"` arrives, so asks answered before the first of their starts
arrives are all told the same machine, past the four. A node places by
the weights it was built with; a higher `keeps` is a change to them.
Headroom is one
sum, its weights
named in `src/placement.rs` to be tuned:

```text
headroom = 1.0 * (1 - processor)               CPU_WEIGHT
         + 1.0 * memory_available / memory     MEMORY_WEIGHT
         + 0.5 * disk_free / disk              DISK_WEIGHT
         - 0.5 * starts / cores                SESSION_WEIGHT
         - 0.1 * sessions / cores              RUNNING_WEIGHT
         - 0.25 * a disk filling               FILLING_WEIGHT
         - 1.0 * each other prefer_not taint   RATHER_NOT_WEIGHT
```

Its `processor` is the more of its `cpu`'s `busy` and its cpu pressure
over 100, or pressure alone where it says no `busy`: how busy its cores
are tells machines apart that wait on none, and pressure still counts
where cores are shared out short. Over still reads from pressure alone.
A share it never said counts as none, and `cores` is its declared
`cores`, else its `cpu`'s, else one. Its `sessions` are those busy
there, since an idle one's memory is already gone from
`memory_available`, and its `starts` those this node placed there by
`"Start"`, or by a `"PlaceToStart"` answered with this machine, that its
room doesn't yet show: each counts until the machine says its room
thirty seconds or more after it, since a room said sooner can't yet
show a session begun, and no sooner than thirty seconds on by this
node's clock, whatever time the room says it is, or for five minutes at
most, kept in memory only,
so a burst of starts spreads across machines alike rather than piling
on whichever led. A `prefer_not` taint such as `disk-filling` is only
a weight, so a machine idle beside one busy may take work despite it;
a disk `filling` costs a quarter of one `nearly-full` or
`critically-full`, its guard clearing what has waited a while, and
a `work_disk` past its first line costs as those do, whatever the
band, and orders its machine after besides, as above. The
answer is `{"placed": {"machine", "passed"}}`, `{"pending": {"misses"}}`
when only a machine out of reach would do and the work may wait, or
`{"refused": {"misses"}}`; each miss names a `machine` and `because`:
`{"lacks": need}`, `{"unknown": need}`, `{"refuses": taint}`,
`{"rather_not": taint}`, `"ranked"`, `"unreachable"`,
`{"stopped": since}` (stopped on purpose, since a time or `null`,
which work that may wait never waits for, since no dial mends it),
`{"leaves_first": time}`, `"unheard"` (its room unknown or said too
long ago), `{"full": most}` (it holds the `sessions_at_most` its own
`declared` gives, or, where that gives none, the one the offer it was
made of promised, judged under the same lock as the starts it counts so
a burst can't overfill it; never a run's, since a run starts no session
and takes no worker home, so a full machine still takes one as its
load allows, though a `"Place"` is refused it as a start is, since a
spawn starts where `"Place"` tells it, unless its work names `cores`,
which only a run may; so a run naming none may go to a machine
`"Place"` said was full) or, for an offer, `{"lives_only": duration}`.
Placement only
chooses: a machine says whether work starts there when asked, by its
own queue and taints, so nothing fits work against its room, which only
ranks it.

`"PlaceToStart"` asks as `"Place"` does, for an asker that starts the
work itself when the answer is this machine, as a pi session's spawn
does, and through `"Start"` when it is another. An answer naming this
machine counts as a start placed here; one naming another counts
nothing, since the `"Start"` that follows counts it there. So a burst of
spawns spreads as a burst of starts does, rather than each being told
the machine the last was. A node older than this answers it as a
request it doesn't know, and an asker then asks `"Place"`.

A machine whose link dropped in the last two minutes may be linked
again within seconds, since a link redials two seconds after a drop.
So work that names such a machine, which misses it only for being out
of reach, is answered that machine by `"PlaceToStart"`, and a
`"Start"` naming it, placed first as an ask that starts nothing,
waits for its link where that is all it misses there, then is placed
as any start is. It waits up to 25 seconds from when it was asked, so
one that already waited for room under its limits waits that much
less, and none once it waited 25 seconds. A start placed on another
machine then waits on that machine's answer for what is left of 115
seconds from when it was asked, at most 90 and at least 30, so its
wait for room, for a link and for the answer together stay under the
two minutes the harness waits on a start, and the harness never asks
again while the first is still going. A link that keeps dropping
redials more slowly each time, so it may come back only after the
wait: its waits double from two seconds to a minute, and on to ten
minutes while its machine has never come up since the node started,
by closing or saying nothing before its hello, however long its dial
took to say so. One that came up once keeps to a minute, so a laptop
asleep or cut off links again within a minute of its waking, and one
that comes up and stands over a minute starts the waits over. Each
wait is drawn (RETRIES.md), so ways that failed together are not
dialled together again: evenly from half the wait, or from two
seconds where that is more, which what the last dial started is
always given to end, up to the wait, so a machine that stays down
is dialled a third oftener than its waits say, as a mean; the wait
after is doubled from the
whole and never from the part drawn. A node that keeps more ways than
one draws up to no less than two seconds and a fifth of a second for
each way it keeps and one more, since each machine it dials is
dialled by as many others: one keeping 55 ways draws its wait after
a drop across 11.2 seconds. A machine a window watches
(`"DialTurn"`) is drawn no such stretch. A wait
also ends, and the waits start over, where the node sees its own
machine move to an address it can send from, since a dial that failed
over the network it left says nothing of the one it is on now: the
way is dialled once the addresses have stood four seconds since the
move was counted, a network coming back in pieces, or two seconds
after its last dial failed where that is later, and a move seen
while that dial still hung counts. A move counted before the last
has stood four seconds is the one they run from, and one taken as
the network's return while the ways the last return woke are still
being dialled wakes none and starts no wait over.
A move to no address ends no wait, and one that comes before the
last move has stood four seconds has no way dialled for that move:
the next address to come is waited on afresh. A move
hurries one way three times in ten minutes and no more, so under an
address that flaps on, a way that came up before is dialled
twenty-two times in the ten minutes from its first hurry where the
moves come seventeen seconds apart, and twenty-four where they come
some two hundred seconds apart and each hurry has its waits in full;
where they come three seconds apart the addresses never stand, and
the way is dialled as its waits alone dial it.
Ten minutes that open on a dial of its waits a few seconds before
that first hurry hold one more of each. The node's
error output says when a way has spent its three, once in ten
minutes, as `the link over W was dialled early 3 times in 600s as
this machine's own addresses moved, and is dialled early at no move
more until one of those is that long past`. A move taken as the
network's return in a wait of two seconds, as the one after a link
that stood over a minute is, shortens nothing and spends none. A way
whose every dial since the
node started closed or said nothing before its hello is dialled once
at a move that hurries it, and then waits what it had, or a minute
where that is longer, doubling again from there, where any other
starts its waits over: so a node started off the network, its waits
grown past a minute, dials its machines again a minute, three and
seven after the last move that hurries it as its network comes, and
a machine that is gone, its waits grown to ten minutes, is dialled
six times in the ten minutes from its first hurry by moves seconds
apart and nine by moves some two hundred seconds apart, where its
waits alone dial it once, and ten in ten minutes that open on a dial
of its waits a few seconds before the first of three hurries. The
node's error output says which program's start waited and whether the
link came back, and when `"PlaceToStart"` answered a machine its
placement kept as missed. A machine out of reach longer is judged at
once, as before, and `"Place"`, which starts nothing, never waits.

`{"DialTurn": {"machine", "within"}}`, a connection's first and only
ask, is what dials `machine` otherwise than as the node's own link
asking its turn: a window's join, after its connection dropped and
before it dials again (RETRIES.md). The node answers from its one
budget of dials. `{"Ok": {"DialTurn": {"In": {"millis"}}}}` says how
long from the answer the dial starts: at the first moment no dial
started within half a second of it and none of `machine` within a
second, and counted as one of the node's own, though no further than
30 seconds ahead, past which the wait is still answered and counts
for nothing. Where a way of the node's own waits on those paces, the
start before the turn's is kept for it: every other start is the
node's while its ways wait, so asks that never end halve the pace of
its own dials and never stop them, and a way that waited while ten
starts or more went to asks says so in the node's log as it is
dialled, no oftener than every ten minutes. `{"Ok": {"DialTurn":
"NotYet"}}` says the node keeps a way to `machine` and no link of its
own there stands, so a dial now would reach nothing the node could
carry; or that seven dials of `machine` not known to have reached
their login started in the last fifteen seconds; or that five turns
were given here for it in that time, which is as many of the seven
as asks fill, the last two being kept for the node's own dial of it.
The node can't see a window's dial end, so each turn it gives counts
as one that ended before its login. With `within` over nothing the
ask is held while any of those is so, that many seconds and a minute
at the most, and answered `In` as the link stands and the fifteen
seconds of the oldest that is too many are past, its turn a second
after the link's own dial or more, so the asker waits on the node's
word and not on a tick; an asker that hangs up leaves the wait.
Machines the node keeps no way to are answered by the paces and that
count as one machine is, whatever each is named, and are watched
nowhere: the node keeps no name but those of its own ways. Asking
marks a machine the node keeps a way to as one a window watches, for
ten minutes from the last ask: its way goes ahead of the others that
wait for a turn, draws no window after a drop, and, where it waits
out more than two seconds as an ask comes, the stretch drawn after
a drop among them, is dialled two seconds after its wait began,
which spends one of its three hurries in ten minutes as a move
does; an ask in the ten minutes after has it dialled no sooner. An
ask that found no way waiting, as one that comes while the link
stands, hurried none and leaves the next its early dial. Any process
that reaches the node's socket may ask, and changes nothing else by
it. A node from before
this answers that it is no request, and the asker keeps to its own
drawn waits.

Each placement, by `"Place"`, `"PlaceToStart"` or `"Start"`, is kept
as a JSON line in `placements/<date>.jsonl` in mycelium's folder, a file
for each day of the machine's calendar, so a monitor can judge how well
work was placed and a replay can place it again under other weights:
`at`, `start` (whether it was a start, or an ask to start answered
here), the `work`, every machine's facts as placing read them
(`machines`; of work that needs a machine by name the line says the
machines named alone, here, in `loads` and among those refused, and
of such work that started nothing in how each was `judged` and which
were passed too, since it could go to no other),
each machine's `loads` (`sessions`, `placed` starts
beyond what its room says and, where runs it placed there still count
any, their `cores` and the GiB of their `memory`), and the `decision`:
the `placement`
answered and, for each machine, how it was `judged` (`machine`,
`qualifies`, `over`, `unheard`, how many preferences it met as
`preferred`, each count of cores or of memory a run needs being one
more, and which as `met`, a true or false for each in the order they
weigh, earliest most: the counts of cores and of memory a run needs
first, as the work names them, then each preference in the work's
order; left out where the work prefers nothing, its
`headroom`, and its `chance` of being the one chosen,
one in as many as the draw was among and none for the rest), and the
`weights` that weighed them (`cpu`, `memory`, `disk`, `session`,
`running`, `rather_not`, `filling`, `near_best` and `keeps`; a record
without them was weighed by the starting ones of before `running` was
said, one without `running` weighed each session running as a start,
by `session`, and one without `keeps` chose among those with the most
headroom, whether or not they cost money). A record without `met`
is judged in hindsight by `preferred`, how many each machine met.
A line says no machine's facts whole: `machines` is written empty and
`moved` says each machine in its place, in the order they were
weighed, as a pair of the `hash` of facts the day's file says before
the line and a JSON merge patch of what moved in them since. Those
facts are a line of their own in the same file, `{"hash", "facts"}`:
`facts` a machine's facts as placing read them, and `hash` the first
16 hex letters of the SHA-256 of them as JSON. A node writes a
machine's facts before the first line of a day that names them, since
a day's file is read alone. It writes them again once what moved in
them runs past 1024 bytes or, laid over them, would not read back as
the very machine placing read, and once 1000 lines have named them,
so facts lost to a torn write cost a machine no more lines than that.
A reader lays each patch over the facts of its hash. A line that names
a hash its file doesn't say before it is passed over, and `placements`
says on its error output, once for the file, how many such lines it
holds and which hashes they named. A line kept by a node from before
this, which says each machine whole in `machines`, is read as it
stands.
A placement
the node can't keep is said on its error output and answered all the
same. An ask of where work would go, a `"Place"` or a judgement of
`"Takes"`, is kept at most once a minute, by its `at`, since a
line of work that names no machine says something of every machine
and a busy node is asked thousands of times an hour; work placed to
start or to run is kept each time.
An ask to start or to run that is placed nowhere is kept at most
once a minute too, since one held for a machine that is gone is
asked again each minute; any ask placed nowhere is counted apart
from those placed, so it never takes the minute's line from one a
replay reads. A `"Start"` placed nowhere is still kept each time.
When a day's file is
first written, and as a node keeps its first line, the files of days
more than 3 before it are let go, so the log holds about three days;
`mycelium placements` asked for more hours than that judges what is
kept. Only a plain file named as a day goes, and the node's log says
each one that goes and how many bytes it held.
A processor reading that isn't a number counts as none, so every
`headroom` is a number.

`"Takes"` judges each of `starts`, one after another, as `"Start"`
would: by the asker as its own declared fence makes it, then the book
of starts, then placement. It answers the last one's placement, or the
refusal the first refused would answer. It starts, counts and books
nothing; its placements are logged as a `"Place"`'s are, at most one
a minute, as placements and not starts. The
book weighs the starts together: the person's stop on agents' starts, a
session coming back already, and the hour's limits, past which a start
would wait longer than a minute from when the one before it would have
gone. With `ordered`, an agent's start that is word for word a carry's
arrival is weighed uncounted, as the carry line its order keeps would
free it; that line is kept only after the ask, and the start itself is
still held to it. With `ordered`, an agent's look is refused, before
any start is weighed, where a session whose arrival it names ran on
this node again after three failed carries of an agent's begun within
the hour, as an order of that session would be (Carrying a Quest).
A look said `told`, as a command says the one it asks again of
sessions it already told, is not refused so; all else a look is
judged by stands.
At most 128 starts are weighed in one ask. It weighs
the realm's machines alone, never a machine made from an offer. It
holds no room either: the carry's starts follow it by as long as its
sessions take to end, up to 15 minutes, and other starts in that time
may use the hour's room it found. It is this node's judgement alone,
too: a machine a start is relayed to judges it again, and may still
refuse it once the carry's sessions have ended. A carry asks it before
any session is told (Carrying a Quest). A node from before it refuses
it as a request it doesn't know, which refuses the carry too, saying
this machine's node is too old.

`"Start"` places `work` as `"PlaceToStart"` does (as `"Place"`,
an agent's start held to `runs` too, and one carrying a `zone` a cut may
be given, not preferring `"trees"` itself, would rather a machine
cutting its tree, below) and starts `command` held
there through the person's login shell (`$SHELL -lic`), so it has their
environment rather than the node's, and the realm's kit's tools first on
its path where its node is given a kit (`--kit`) and carries it, having
found no agent could change it, as a machine's `kit` says above: put
there after the profile runs, since a profile, or a Mac's `path_helper`,
sets the path
afresh, and a login shell that isn't interactive may never read the
file adding the person's own. It begins in `folder`: a full path
on that machine, or a path within its home, such as `src/core.nix`,
since each machine's home is its own; `mycelium start --folder` says a
folder under home that way. It begins in its home when `folder` is
none. One naming a `folder` that machine hasn't, or can't look at, is
to be refused on every machine, nothing begun, as `tern has no
folder src/elsewhere, which the start names` (a path within tern's
home), since the work it's for is there and home won't do. Home once
stood in for such a folder, for a checkout kept at the same place
under its asker's own home on each machine, and two callers still
lean on that, so each is left it until it names none: a start begun
under its asker's own home, as a harness's spawn to a machine other than
a worker machine is, and the person's own start in no fence, as their
launcher's start of a session on a machine is. So it is refused today
where `strict` is true, and where the start came in a fence, as a
cell's always does and the person's own only where they ask one, and
that machine's launcher begins it under another account's home
(`--worker-uid`, below), where none of its asker's checkouts ever
was. The rule is one for every machine, and the step
is by who still leans on home, never by what kind of machine it is.
Either is begun all the same where that machine cuts the start a tree
for its `zone` (`trees`, above), which gives it the folder it works
in. A
sprout's start is strict; any asker may make one so. The node a start
is asked of makes it so itself where it names a `folder` and its
command is pi resuming a session, `--session` and the session with at
most `--model` and a model after them, since pi begun at home would
ask whether to fork that session there. It reads the start as it was
asked: a session the node brings back, which names no folder, is held
to none, and a start another node relayed is taken as it came. So a
start resuming a session that isn't strict carries only a folder a
node pinned as where it ran, and is held to none where a launcher
begins it under another account's home either, for good: a rescue
that is refused leaves its session closed. A
start that isn't refused so, names a `folder` that machine hasn't and
begins in its home is said in that machine's log, once a start, as
`tern has no folder "src/elsewhere", which a start names, so it begins
in /home/worker, its home: an agent's start`, or `the person's start`.
A strict start naming no
machine that the machine placement chose refuses so is placed again on
the asking node's machine alone, as a sprout's is (below). A start
that machine runs within its strict fence's launcher is refused so
too, strict or not, and whether or not its tree is cut, since that
fence won't let a command write home, and so is one there that names
no folder, or names home itself, as `` tern would begin this start
at home, which its strict fence won't let it write, so the start
must name the folder of the work it's for: `mycelium start --folder
DIR -- COMMAND` ``; one where pi fences itself begins in its home as
ever. Where the start is a sprout's, the node the sprout was asked
of, at either socket, says that refusal to its asker ending on the
sprout that names a folder, `` `mycelium sprout --in DIR -- WORDS`
``, since its asker made no start; how it opens is the same word for
word. The node that asked reads that refusal by how it opens, up to
the colon, as nothing begun there, so it reads one that ends before
the colon the same, as a node of an older kit says it. Known wrong:
a node of an older kit reads only those shorter words so, and takes
the longer ones as a start that may have begun: it tells its asker
the refusal where it would have placed the start again, and counts a
carry's start as sent. One held strict that names a sprout's own
folder that isn't there, and that goes within the words that make
it (`trees`'s `own`, above), is begun all the same: it begins in
the folder made, never at home. Known wrong: where the words that
make the folder fail, its command runs in its sessions' home, which
that fence won't let it write, its asker answered before the
failure. A sprout's command ends itself there, saying that it would
begin in that machine's home, as below, and a lane's asker meets
that end as it meets any lane's whose program ends before a session
of it is present (The Worker Socket). `strict` is false where it
isn't said and isn't written when false, so a node, or a link's end,
from before it reads the start as ever, dropping `strict`, and it
begins in that machine's home; a sprout's command then ends itself
there ten seconds on, saying that it would begin in that machine's
home and the two causes it can't tell apart: the folder asked for
isn't on that machine, or what starts sessions there began it in home
and not in that folder. One made by a build from before this
says the first alone, that the machine has no such folder. A node
knows a sprout's command behind either saying; a node from before
this knows it behind the first alone, so a command that
says both is no sprout's to it.

One folder a strict start names is made by the node it lands on: a
sprout's own, for work with no repository (`"Sprout"`, below), which
is `.local/state/mycelium-sprouts/<id>` within home, said by those
parts alone, `<id>` shaped as a sprout's id is. That root lies beside
mycelium's own state and never within it: the records a node trusts
are there, which a harness keeps closed to its sessions' commands, so
a session begun within them could run none. The node builds the
path itself from that id under that one root, and takes nothing else
a start says for what it makes. From its sessions' home down it
makes each part that isn't there closed to every other account (mode
0700), and enters each only as a folder, no link, that its own
account owns, by the folder before it and never by a path, so nothing
is made through a link or in another account's folder. A folder that
stands is begun in as it is. Where it can't, the start is refused,
nothing begun, as `tern can't begin this in
/home/kestrel/.local/state/mycelium-sprouts/<id>, which it makes for
work with no repository: <the part that stopped it, and why>`; it
never begins in that home instead, where a session's fence would open
all of it. Where that machine's launcher runs the start as another
account than the node's (`--worker-uid`, below), the node can't write
that account's home and makes nothing: the start begins in that home,
unless the folder stands there, as a start with no tree does on a
worker machine, whose launcher begins it there whatever folder it
names, and the log says the line above of a folder that machine
hasn't. A worker machine and the person's machine so differ in where
such work begins, unless the worker machine declares the program that
makes such a folder (`trees`'s `own`, above), which its launcher
runs. Nothing takes the folder away when
its session ends. A node from before this refuses the start as
naming a folder it hasn't, and a strict start naming no machine is
then placed again on the asking node's machine, which makes it.
Where that machine's node is given a worker account other than its
own (`--worker-uid`, The Worker Socket), the launcher of a start's
fence runs it as that account. So a folder such a start names from
home, as `src/reef`, is found under that account's home as
`/etc/passwd` gives it, where the checkouts it works in are, not the
node's own, which is closed to it; with no home recorded, the node's
own is used. An agent's `"Run"` there reads the same home: a folder
it names from home is found under it. One naming no folder, and told
no scratch, its quest's or one kept for the machine that asked it
(a run's `TMPDIR`, below), begins in it where it is taken at the plain
fence, or where its command's first word names the realm's agent or
`pi` bare. Taken strict with any other command it is refused by the
machine that would run it, before anything runs, since that fence
won't let a command write home, as `` tern would begin this run at
home, which its strict fence won't let it write, so the run must
name the folder of the work it's for: `mycelium run --folder DIR --
COMMAND` ``; the log keeps it after `a run is refused:`. The
person's run sent to a worker machine not booked here for him is run
there as an agent's, so his plain run naming no folder begins in
the scratch that machine keeps for his, and in that home only where
it keeps none.
A start within that launcher is refused
too, before anything starts, where that account can't enter its
folder: each folder from `/` down to it must let the account search
it, by its owner's bits where the account owns it, by its group's
where its group is the account's primary group or one naming it in
`/etc/group`, and else by everyone's. The refusal names the folder,
the account and the first folder that stops it, as `` tern can't begin
this in /home/kestrel/src, since its launcher runs it as account 1001
(worker), which can't enter /home/kestrel; ask again naming a folder
that account can enter. Where the work lies in none, or the start
named none and tern chose this one, what mends it is /home/kestrel
opened to that account on tern, which is for whoever keeps tern to
bring about: a session that meets this tells its orchestrator, as a
finding ``.
An account its machine's records don't
hold is never judged so, since its groups are unknown, and a node
given no worker account, or its own, judges no folder. An agent's
`"Run"` there is held to the same, its refusal ending instead on a
folder that works, whether it named one or none: `` ask again naming
a folder that account can enter: --folder /var/empty names one ``.
And one naming a `folder` that
machine hasn't, or its node can't look at, is refused before anything
runs, as `tern has no folder /srv/reef, which the run names`, or of
one named from home as `tern has no folder src/reef under
/home/worker, which the run names`, saying the home it was looked
for under. The node's own home once
stood in for such a folder, so the run was refused as unable to enter
a home it never named, or ran there where that account could. Any
other run naming a folder its machine hasn't still begins in that
machine's home, as a start begun under its asker's own home does,
until its caller names none.
A `"Run"`'s process the node starts itself, as its own account,
standing in the folder the run begins in, whatever account a launcher
then runs it as. So a run that would begin where the node's own
account can't enter is refused before anything runs, that account
judged before its launcher's, as `` tern can't begin this in
/home/worker, since its node starts it as account 1000 (mycelium),
which can't enter /home/worker; ask again naming a folder that
account can enter too: --folder /var/empty names one ``;
and one that would begin in what is no folder, as a home the
machine's records name that isn't there, is refused as `` tern can't
begin this in /home/worker, which is no folder there; ask again
naming a folder that is: --folder /var/empty names one ``.
A run a worker machine beside asked, which may name no folder, is told
neither: it begins in the scratch of its quest, or at a commit in
the folder this machine laid for it, read again as it is entered,
or is refused as beginning nowhere, `the folder it would enter
isn't the one its commit was laid in` where what was laid there
leads elsewhere. Where the account its launcher runs it as can't enter
that scratch, a run a machine beside hands on is refused before anything
runs, in words that name no folder to ask with: `` tern can't begin
this in /srv/scratch/QEST-20261206-TIDING/tmp, since its launcher
runs it as account 1001 (worker), which can't enter /srv/scratch; a
run handed on from a machine beside names no folder, so asking again
mends nothing: what does is /srv/scratch opened to that account on
tern, which is for whoever keeps tern to bring about: a session that
meets this tells its orchestrator, as a finding ``.
A start's holder runs as the node's own account and stands in the
start's folder before any launcher runs. So a start is refused the
same way, launcher or none, where the node's own account can't enter
its folder, as the kernel answers the node, a list of who may enter a
folder counted with its bits: `` tern can't begin this in
/home/worker, since its node holds it as account 1000 (mycelium),
which can't enter /home/worker; ask again naming a folder that
account can enter too. Where the work lies in none, or the start
named none and tern chose this one, what mends it is /home/worker
opened to that account on tern, which is for whoever keeps tern to
bring about: a session that meets this tells its orchestrator, as a
finding ``.
A worker machine opens its worker's home to
the node's account, or a start naming no folder is refused so there.
The answer is the `machine`, the `held`
id, the `folder` it began in, and `attach`, the words that join it from
a terminal on the asking machine, to be run as given. It comes the
moment its holder holds, so it never says how the program fares. A
start a node made on its own machine whose hold fails within a
minute of that is said on that node's log, once: `hold <id> <how> at
once, as it was started` inside three seconds, and `hold <id> <how>,
<n>s after it was started` after them. `<how>` is how its program
ended, as its outcome keeps it (A Held Session); where its holder
kept none it is `kept no outcome, as its holder exited <code>`, or
`was killed by signal <n>`, or `ended, how it did unread` where the
node couldn't wait on it, which says nothing of whether its program
had begun; one kept that won't read is `kept an outcome that won't
read` before the same words. One ended as asked, or well, is not
said. A start another machine's node answered is looked for by the
node that asked it there, where it starts a session of the realm's
agent that no carry brings and that resumes none: where that node
sees no session of that hold on that machine, busy or idle, within
the 120 seconds a sprout waits, or 300 where the start carries a
zone, it says once on its own log `the start on <machine> held as
<id>, asked for <quest>, was answered as started and this node has
seen no session of it there <n>s on; it ended nothing of it`, the
quest left out where the start was no cell's or its quest reads as
no quest's id. It ends nothing: the hold is that machine's, whose
own log says how it ended, its session may be present there unseen
where the link fell meanwhile, and `mycelium attach <id> --on
<machine>` joins it or says the same. The arrival of a quest's own
trees and a program that is no agent's show no session, a carried
session is said by its carry, and one resumed waits its turn, so
none of those is looked for. Both lines are owed by a node that
stays up: one stopped meanwhile says neither of the starts it made
or asked before. The
node looks every three seconds, for a minute and a half, at a start
it made that resumes no session, and says `hold <id> parked within
<n>s of its start` on its log, once, where the hold's record says its
program is parked, or the program has said it quits to park
(`<id>.parked`, see A Held Session) with no `<id>.wake` beside that
word: its program quit to park, or quit unasked too often, which
takes up to a minute, and nothing runs in it until it is woken, or
its pi host is away, and it tries again by itself. One that quit to
start again by itself, a wake said beside its word, isn't parked. It
looks no more once the hold has ended, and a node stopped meanwhile
looks at none of the starts it made before. The starter is told
nothing, and one that parks after those looks is said nowhere: both
read it from `mycelium holds`. One resuming a session is never looked
at, since its record says parked while it waits for its turn, and it
starts by itself. A start that
isn't placed, or doesn't start, is an error saying why. One that
names its machine is told that machine's reasons and no other
machine's, and its refusal ends on what its asker does next. Where
each reason is a taint the work could tolerate, it ends with the
flags that ask again, as `: ask again with --tolerate stepping` of a
machine that declares a taint keyed `stepping`; a taint a machine
declares under a key that opens `lacks-` is told the same way. A
taint beside any other reason follows it in the same words with no
flag, since asked again with one the work is refused again. Where a
reason is one no flag lifts, as a machine out of reach, full or
without what the work needs, or a taint no toleration lifts, the
refusal ends by saying so and what is taken meanwhile, as
`nowhere: kestrel is out of reach; no flag asks past that, and work
that names no machine goes wherever one takes it`. What a machine
says a session there would lack is said as it was: no flag is told
for it, since a start that tolerates the lack fails in its first
minute, and the refusal ends
`; what a session there would lack is for whoever keeps kestrel to
mend, and a start that names no machine goes wherever one takes it: a
session that meets this tells its orchestrator, as a finding`. No flag
is told either for a battery so low its machine is let sleep, or a
disk critically full, since a session told one would land where its
work is put to sleep or fails to write, nor for a machine being
emptied, one that says `cordoned` as `never`, since a session told
one would begin where every session is being moved off; a toleration
does lift those, so where they alone refuse the refusal says nothing
of flags and ends
`; work that names no machine goes wherever one takes it`.
Nor is one told for a taint whose key is more than letters, digits
and hyphens or opens with a hyphen, which after the flag would read
as more of the call than a key: its refusal ends
`; the key it refuses by isn't one plain word, which is for whoever
keeps kestrel to mend, and work that names no machine goes wherever
one takes it: a session that meets this tells its orchestrator, as a
finding`. Where no
machine is the one named it is told ``nowhere:
the realm knows no machine "kestrel";
`mycelium machines` lists each one it knows``. One that names no
machine, or two, is told every machine's reasons, such as
`nowhere: skiff lacks system macos; tern is out of reach`, with no
ending. A start that names its machine asks no provider what it
offers, since no offer is of a machine by its name, so its refusal
says nothing of providers; a machine of that name kept stopped is
still started again, and a start told to say it may cost for that
ends there, with nothing after of flags. One that may wait for its
machine while it is out of reach is refused in the same reasons and
ending after `nowhere now, though a machine out of reach would do:`.
A run
refused for its machines' reasons is told them the same way, and so
is a start a machine it was sent to doesn't take. An agent's start is
held to its own
ground as its run is (`"Run"`): every machine looser than this one,
beyond the doors this machine's fence `accepts` for it, is missed as
`looser-ground`, `never`, naming the machine and the fence it lacks,
and a start naming one is told only that, as `this asks as a
strictly fenced agent, so it starts nothing on looser ground: ...`. A
machine made for it is held to the same once it links, and let go
where it is looser. The person's starts aren't, nor is an agent's
reopening: the person's `pi` given `--session` and a bare id, with at
most `--model` and a model after them, and nothing more, in no folder
of the asker's, naming one machine alone. It begins where a start in
no folder begins, in the home folder. An agent may reopen so only a
session of its own quest, or one this node's book says it or its
orchestrator started, judged as the session its process owns alone,
as the kernel and pi's records prove it, as a run's work trees are,
never by the nearest claim, since a pi host's sessions share its
process. Any other is held to its ground, and a refusal for looser
ground then ends `; <id> is reopened from fenced ground only by an
agent of <quest>, one its orchestrator started, or the person`, with
`, and this asks as no session proved alone: <why>` after it where
none is proved. A session whose node said it `Ended` is judged as it
was last carried here, kept for a week once let go, in the node's own
state rather than the mesh's folders, so no session here sees it; one
this node keeps no record of from the last week is reopened from fenced
ground only by the person, and so is one going by its id alone, refused
as `<id> goes by no name of its own here, so it is reopened from fenced
ground only by the person`. A name a reopening asked of the session's
machine without its asker's fence and that went unanswered, which the
asking node keeps, is asked there again only by a reopening of a
session there, let through without its fence again.
A reopening let
through to a machine on looser ground goes there without its asker's
fence, and makes no machine, since it brings back a session where
and as it was rather than starting the asker's work there; one whose
machine is no looser keeps its fence and goes as any start, which a
node of any age takes. Only the session's own
node knows it ended, so a start relayed from another machine's node in
that shape, whether or not it says it carries, is taken only for a
session that ended on this machine, and otherwise refused as `no
session <id> ended on <machine>, so nothing is reopened here`, whoever
asked. A session ended on this machine where one of its sessions has
that id, or where the node's record of every end keeps it as ended
there: a node that speaks for its sessions lets a presence go as its
hold ends, so of a session whose hold is over that record alone says
it, from the look that noted the end. Nor is one
taken for a session that comes back by itself: one
still live (`<id> is still live on <machine>`), parked with a holder
there to wake it, as a running holder's park or a park marker of this
boot names one, the marker where the presence says parked or the
holder's own record says its program is (a park with none has nothing
to wake it, and a marker outlasting its park counts for nothing, so
either is reopened as any ended session), held by a holder there,
carried away or waiting for its turn, each refused with why. One that
never ended there is refused as held or coming back where a holder
resumes it, as it names it in the words and scripts read below (an
id or log path ending in `_` and then the id counts too), or it was
carried away from there or waits its turn there, and otherwise as
never ended there, whatever ids it begins; nor while the carries
can't be read. Once taken, the session is held as being reopened
while its start runs, and another reopening of
it meanwhile is refused as `<id> is being reopened on <machine>
already`. The hold ends when the start here answers, which it does
within seconds, since a holder silent for ten is killed, whether or
not its asker still waits; one stuck before it answers holds it at
most eleven minutes, a minute past the longest an asker waits on one.
A carry's arrival from the machine relaying it, word for word as a
carry writes it, which starts pi only once `pi-carry arrive` has taken
the carry, is judged by the carry, but its session is still held
while its start runs, and refused as being reopened where another
start holds it, or holds a word as written that begins it. Any other
start relayed here is held, in the same words, to each session it
names by `--session` or `--session-id`, alone or with `=`, under any
program or in the script given right after the `-c`, alone or among
other letters, of `sh`, `bash`, `zsh`, `dash`, `ksh` or `mksh`, where
every word between the shell and the `-c` is a flag, reading only
`$N` and `${N}` as its positional parameters, and to each id a log's
path may end in, what follows each `_` of its name.
Each word it names as written is held, too, to each session here that
word begins, and to each another start holds that it begins, since pi
opens one so; it is refused where another start holds, as written, a
shorter word that begins it. A holder whose command names a word
beginning a session, which no session there has as its id, holds
that session too. Each is refused where one comes back by itself or
is being reopened, or while the carries can't be read, as `no start
naming a session is taken on <machine>, as its carries can't be
read`, and held while its start runs, though it need not have ended
here, since its asker fenced it. A start only shaped as a
carry is held so too. A refusal of a session a word begins names the
word as asked, and a log path's tail begins nothing. An id a script
works out as it runs, a script in any other shape or shell, as after
`-o pipefail` or `--` or reading `$@`, or a resume naming none, as
`pi --continue`, is not judged. A start asked of the node itself and
placed on its own machine takes the same holds while it starts there,
never as it waits for room or a machine. Inside them it is judged by
two things alone, each refused in the words above: a session it names
is held where a holder there resumes it already, read by that holder's
command as written above, and is coming back where it was carried away
from there or waits its turn there. On either road a holder's word of
a session holds it unless sessions stand in that hold and it is none
of them, as the node last judged them: a pi may leave the session
its command resumed for another without ending, as on a fork, and
its holder's record keeps the command it began by, which then names
a session nothing runs. A hold nobody
stands in yet still holds what it names,
as does one a host's session is joined in, and one whose session's
id the named word begins. A hold whose program is mycelium's own join
of a host's session (`attach --host`) holds the session it names only
while that session is joined in it: its holder keeps the window while
the host is gone, and that program resumes nothing by itself. So a
session a window resumes,
whose pi has yet to say a presence, is begun a second time by no start
asked of its own machine, the node's own after a boot among them. One
still live or parked there is refused nothing on this road, since a
hand's reopening of a session whose record went stale, or whose wake
was refused, begins it there; and where the carries can't be read the
turns waiting alone say what is coming back. The node's own start
that brings a session back, after its carry failed with nothing
started or after a boot, is not held to that session's coming back,
since the carry from here is what it answers. It is refused, too,
where another start, relayed or asked here, holds one of
them, as a relayed start is, and the two refuse each other only while
both start. A reopening let through without its asker's fence is
asked only of a node whose
link says `reopens`, since one older
would take it as any relayed start, so one asked of an older node is
refused as
`<machine>'s mycelium is too old to judge a reopening`, and one no
link reaches as `no link reaches <machine> now to judge a
reopening`. The person's, one held to its asker's ground, and one on
ground no looser go as any start. A start relayed from
another machine's node is pinned to this one, which is never looser
than itself. A node run as a systemd unit
starts each holder in a scope of its own, `mycelium-pi-<held>.scope` in
`agents.slice`, so the session outlives the node and is weighed as an
agent's, never on the floor kept for the person's own programs. The
scope is made with `OOMPolicy=continue`, as one a terminal's hold is
started in is: where the kernel kills a process in it for memory, as
a tool the session ran, that process ends by the signal and the
holder and its program go on, where a scope given no policy is
stopped whole. Nothing then stops the scope, whichever process was
killed: where it is the program, its run ends as a killed run does,
and where it is the holder the hold is lost, its program left with
no terminal, which ends pi but not every program. In both, what
the program started and that doesn't end with it runs on in the
scope, named in no list of holds, until it ends, the machine shuts
down or the scope is stopped by hand, as
`systemctl --user stop mycelium-pi-<held>.scope` does. A scope keeps
the policy it was made with through every park and wake, as
`systemctl --user show -p OOMPolicy mycelium-pi-<held>.scope` says
of it, so one made with none is stopped whole still until its hold
is ended and its session held anew.
The policy answers the kernel's kill alone: a service that kills a
whole group for memory, as `systemd-oomd` does one it is set over,
ends the session whole. A
start placed on
another machine is asked of it through the link this node keeps to it,
without the tools its work prefers, since a node too old to read one
may have been preferred and would end the link rather than answer, and
without any need or preference for `cloud`, which was met here and
which a made machine's older node can't read either, and
its `attach` comes back as the words that join it over the dial,
as a held session's `attach` says, such as `mycelium --realm work
attach --on kestrel <held> -- ssh -t -o ServerAliveInterval=5 -o
ServerAliveCountMax=3 -- kestrel mycelium --realm work attach
<held>`. This node builds those words itself, from its own realm and
the `held` id the answer names, and none of the words the other
machine says join it is among them, since whoever joins the start
runs them on this machine. Only whether it said any is read: a start
it says nothing joins comes back with none, and so does one whose
`held` is no id, 1 to 64 ASCII letters and digits alone and never
`self`, the rule the node that counts the start refuses such a one
by (The Worker Socket): here it is still answered as started. A
lend a session asks through its worker socket is kept in no book of
starts, so its `held` goes back as its lender said it, judged here
alone and only for the words that join it; so is the one hold a node
lets by, of a gate or a lend it asked itself. A start asked through
a link fails with a reason when no link reaches the machine, its
mycelium is too old to start sessions, or it doesn't answer within
the wait its asker gives it: what is left of the node's, said above,
or 90 seconds of a lend asked through a worker socket.
An ask that says a cell made it, by a word a node proved or counted,
and that is refused because the other machine's mycelium is too old
for it (a start or a reopening its node counted as a cell's, an end of
a hold by a session, by its starter or by that starter's orchestrator)
is refused in those words and then: that no ask of a cell's lifts
that, that it isn't the person's to do by hand, and that its asker
tells its orchestrator, as a finding, naming the machine. Every other
is refused in the first words alone. Four of them the asking node
reads whole or by how they end and answers in its own: an ask how a
session stands, of a worker machine's starts, of a stop's record, and
for a quest by no view's name. The rest a node or the person asks, or
may, and the person has no orchestrator to tell: an update, a take, a
stay, how a take went, whether an arrival began a session, how a start
weighs, what a worker machine senses, a start or a reopening its node
counted as the person's, a run the person asked, an end of a hold by the
person's own login, and those that say nothing of a cell: a start no
node counted, a steer, a carry, a lend, a session's entries, a quest's
view, and a run, whatever it says of who asks it, since a node says an
agent asks one wherever it can't tell who does.

A start that no machine of the realm takes first has a machine the
node made and its provider stopped started again, where being stopped
is all that keeps the start from it and whoever asks may be placed
there once it links, as a booking below says: `PROGRAM start PLACE`,
told who asks in `MYCELIUM_ASKER` as a make is, given five minutes.
The program starts only a machine it stopped and still keeps, for
whom it serves, and ends with a failure otherwise, saying why on its
standard error. Once it ends well the node dials the machine again,
or leaves it to what keeps it linked still or to a dial of it on its
way, as after a maker's word below, so one keeper keeps a make
linked, and dials it no more where what kept it linked is letting
it go or another make of its name is booked at another place; and
the start waits for its link as one waits for a machine just made,
so a machine that kept its lanes is used before another is made
beside it. Linked, a machine made or started again is given 15
minutes more to be handed what its own record says a session there would
lack, where that alone keeps the start off it: a made machine's tokens
come to it from elsewhere, by a timer of ten minutes where this was
seen, so minutes after it is up, and a start judged on its first word
would be refused with the machine standing empty. A start that
tolerates the lack waits for nothing, and neither does one that
something else keeps off the machine too, whose refusal no feed
would mend. The wait goes on through a link
that drops and through a record of the machine that can't be read,
neither of which says whether the machine was fed, and the start goes
on the moment the machine no longer says it lacks a thing the start
minds. It ends at once where the machine is stopped or its own
record says it left the realm, which no feed reaches, and the
refusal says that alone: `osprey was started again, but was stopped
as it waited to be handed what it lacks, and is kept as it stands`,
or that it `left the realm as it waited to be handed what it
lacks`. The wait wakes for a leaving as the time the
machine's record names comes due, and looks once more as its own
time runs out: a stop, a leaving or a feeding the node was told
nothing of since the wait last woke ends it as any does, and is said
so too. One stopped so, or at
any time after a start that waited on it saw it link, is started
again for the next start it would take, however lately its provider
was asked. The node's
log is told as the wait begins, with what the machine lacks, and as it
ends: `osprey's own record no longer says a session there would
lack delta, 70s on`, `osprey wasn't handed what it lacks within
900s`, that it was stopped or left, or that it was out of reach or
its record couldn't be read as its time ran out; and once where
the wait goes on with no record of the machine, `osprey's record
can't be read 40s into the wait`. Whoever asked is told nothing
meanwhile and has most often stopped waiting for an answer by then.
A refusal after the time ran out says `osprey was given 900s to be
handed what it lacks`, and where the machine was out of reach then,
`and it was out of reach as they ran out`, or where its record
couldn't be read, `its record can't be read` and `nothing says
whether it was`: nothing is kept of either, which may have been
fed since. A machine given its time and left
unfed is not waited for again within the hour while it lacks all it
lacked then, in whatever order it says them and whatever it lacks
beside: the next start it links for that minds a thing it lacked
then is judged at once, and its refusal
says `osprey was given 900s before to be handed what it lacks, and
lacks the same still`, naming the time it was given, or of one that
lacks more beside, `and lacks delta still`, naming what it was
given that time for. A start that minds only what the machine lacks
beside waits, since no time was given for that. The hour ends
sooner where the machine, up still, is seen to say no longer a thing
it lacked: handed any of it, its feed works and was late, so the
next start it links for waits again. One that lacks more beside was
handed nothing, and is kept as it was. Only what a machine says
between links shows that, since its first word at a link is always
that it lacks what it has not yet been handed. It is kept by the
machine's name and only while the node runs, so a machine made under
a name of its own is always given its time. Two things are not
waited for. A machine whose node links
before its harness has said anything of what it lacks is taken at
that word. And the time is given for the start a machine was made or
woken for. A start asked meanwhile that is placed nowhere, and that
what the machine lacks alone keeps off it, waits beside that one for
what is left of the machine's time, where before it went on to a make,
one machine for each such start: the log says `waits beside the start
that machine linked for`. It holds nothing back for good: the start
goes on as any does, to a make where it may cost, once the machine no
longer says it lacks the thing, it is stopped or leaves, another
machine would take the start, counted there as the wait ends so one
place takes one such start, or the machine's time is out, and a
refusal after a wait that ran out says so, `it waited beside the
start MACHINE linked for, and MACHINE was given 900s to be handed
delta and wasn't seen to be`. A refusal after a wait that anything
else ended says that last too, so a start refused late is told what
it waited for and how long: `it waited beside the start MACHINE
linked for until MACHINE was stopped, 840s in all`, `until MACHINE
left the realm`, `until MACHINE's own record no longer said a
session there would lack delta` or `until OTHER would take it`. A
start that may not cost waits the
same, the machine being the one place it has. Who asks such a start is
read once, before it waits, and held for all it does after, as a
make's asker is told as it was though it ends meanwhile: its asker
has most often ended by the time the wait is over, and read again
then the person's own start was told as `unknown`'s, refused the
machine it had waited for and sent on to a make. The machine's time is
said only while a start it linked for waits, answered or not, so a start
asked after that waits beside none. One that waits beside already
waits on for what was left of the machine's time as its wait began,
though the start the machine linked for is dropped meanwhile: the
machine is handed what it lacks over its link, whatever becomes of that
start. Where the machine is never handed it, every start beside it
goes on in the moment its time runs out, each to a make of its own
where it may cost, and each machine made so is given its own time
anew, being made under a name of its own: a refusal then comes as
late as the wait, the link and that second time together. The log
says each start as it goes on, with the machine it waited beside,
`osprey wasn't seen to be handed delta in what was left of its
900s`, so makes that come together are read back to the machine
that wasn't fed. Any other start asked after the
machine linked is judged on the
machine's word as it stands (one asked again under the same name joins
the first). One that costs is started only for a
start that says it `may_cost`. Where none is started the start goes
on to a make, and a
refusal then says too why the stopped machine wasn't started: what
it costs, that its provider is no longer asked, or its provider's
words. Starts the machine would take meanwhile share the one asking:
its provider is asked once, apart from the start that began it, so an
asker that gives up ends nothing, each start waits for the one answer
and then for the link, and none has it asked again until a start
that waited on it has seen the machine link, after which one stopped
is asked for anew; or, where every asker gave up before the link,
until the time a link is waited for has passed since it ended well.
A machine that reads up by the time a start would ask, started for
another since that start was judged, is asked for by none: its
start rides the asking that ended well, where one stands, and so
lets go of it at the link; where none does, or one stands not yet
answered, it is answered for at once and goes on to its link. The
log is told which, and told of a stopped machine's start that rides
an asking ended already. The read and the beginning of an asking are two
steps: a machine that comes up between them is asked for once more,
its provider refuses, and that start
goes on to a make. A machine started
so that a start then doesn't begin on is not let go for want of that
start: it stands as any machine the node keeps does, let go once it
stands empty or its time is up.

A start that no machine of the realm takes, nor one started again,
has a machine made for it.
The node asks its providers what they offer and judges each offer as
it would a machine, by the facts it promises, and for an agent's start
by the fence its `declared` says the machine would run, which must be
as firm as here and name its `runs`: a fact it doesn't promise
meets no need, and none is a machine already named. An offer whose
`hourly` is nothing, written with any number of zeros, may be made for
any start, so a provider lending machines that cost nothing is as easy
to start on as a machine of the realm. One that costs is made only for
a start that says it `may_cost` (`mycelium start --may-cost`), or for
the person's own start that names a machine or needs `"cloud"`, since
he pays for what he names; a start that doesn't is refused, saying
which offer would have done and what it
costs, and nothing is made. Of those that would take the work, it makes
one of the cheapest an hour within a currency, one costing nothing
before any that costs and a currency's code deciding between two that
cost in different ones, as no rate is known, after taints and
preferences, as
`PROGRAM make SHAPE --lasting SECONDS`: the work's
`lasts` and ten minutes to hand over, though no longer than the offer
lives, or as long as the offer lives where the work doesn't say. It
makes none where neither says, since no machine is made without an
end. The program is told who asked in `MYCELIUM_ASKER`: the address
of the session the kernel and pi's records prove asks, as a steer's
asker is proved, as that session's own presence says it; else
`person` for the person's own login; else `unknown`, as for an agent
no session is proved for or a session whose presence says no address
of letters and digits (told in capitals). On a Mac a session is
proved by what the machine's tools list, which fences habit alone (A
Node Tells a Session to Carry Itself). A session the person granted
is told
`person`
instead, while its grant stands: `grants.json`, beside the node's book
of makes, is a JSON list of `{"address", "said", "at", "until"}`, the
session's address, the person's words granting it, when they said them
and when the grant ends. Its makes are booked for the person, so the
person's own starts may use them; its own fence still holds its work.
A file that can't be read, or a grant past `until`, grants nothing.
The node's journal, and a refused make's error, say
why for each `unknown`. A provider serving only some refuses the rest
by failing its `make`, and nothing is made; it should refuse a `make`
where the variable is missing too, as it is from a node older than it,
though `offers`, `link` and `release` never carry it. A machine made
is booked, before it is dialled, for the asker its make was told: once
it links, a start or run is placed there only when that asker asks, so
another agent's work goes elsewhere or waits. A machine whose book
line names no asker, as one written before makes told askers, is read
as an agent's whose asker is unknown, as its worker mark reads it, so
no asker's start or run goes there, nor is it named a shared machine,
below: releasing it and making another is what serves. The person's own
starts go only to a machine booked for the person, never to one an
agent's make booked, whose worker home that agent wrote. A
preview is held to it as its run would be, and an ordered carry there
of another's session is refused but to a shared machine, below; only a
start pinned to the machine
made for it is not held to it. The booking is the making node's, kept
while it runs and made again as it redials its book. Like the judging
of a run, this fences habit, not an agent set on passing as another,
which runs as the same account; an agent's process left with no agent
above it is judged the person's. A machine named in `agent-rooms`,
beside the node's book of makes, a name a line, past blank lines and
what follows a `#` on any line, is a shared machine, one made for agents
to share: already up and paid for by being so. The node writes it as
`mycelium rooms add` and `rooms remove` ask, though placement
trusts every line, one written by hand included, holding
`agent-rooms.lock` beside it, giving up after 20 tries 50 ms apart,
and putting the new file in place whole: every other line kept as it
stood, its line endings too, synced before it is renamed in, mode
0644, and never written through a link. A name is letters, digits,
`.`, `-` and `_`, at most 253 of them. It names a machine a shared one
only where its own realm's lines in the book hold it made and standing
for an agent, refusing one made for the person, or before makes said
for whom, and one another node made or nobody did, since naming one
lets every agent's work go there. Only that make's own asker or the
person names it one, never another agent, whose work its booking
kept out; a session the person granted names one only as itself,
though it makes as the person. It is judged again once written, and
a machine released is taken out, so no name outlives what it was
judged on, and an add whose second judgement refuses takes out
only a name it wrote. Anyone may take one out, which only sends work
back to the machines it would go to anyway; whoever asks, the node
says on its log who. A file past the most read is never written again.
The node names a machine it made for a proven agent a shared one itself,
as that make's asker would, once the start it was made for lands there,
and again for each such make standing when it starts, so every agent's
work may take its free places rather than ask for another machine. One
made for the person or for `unknown` stays as booked, as does one whose
start failed, which is let go, and one whose name, its provider's word,
isn't a name as above.
Every agent's start or run may be placed there, a granted session's
and one from no one known included, whoever it is booked for, since
its booking says who pays for it and may let it go,
not who may use it; the person's own go there only where it is booked
for the person, never where its book line names no asker, nor into a
worker home an agent's make wrote. Any run the person asks naming one
machine alone, a worker machine not booked here for the person (an
agent's make booked it, or its book line names no asker, read as an
agent's as its worker mark is, or this node never booked it but its link
reached it as a worker, since each node keeps its own bookings), runs
there as an agent's, in the agent fence. So the person's safe word
reaches every worker machine though no session asks it, and the person's
own login still never runs in a worker home an agent wrote. Such a run
is placed as an agent's run is,
and a `"Place"` the person asks of it the same way, so where it is told
the run would go is where it runs: the asking machine must declare the
agent fence and that machine must say it runs commands in it, or the run
is refused, its refusal saying the person asked it and it was sent as an
agent's, and, where no booking on this node names that machine, that
none does, and why none will come: a node books its own makes again as
it starts, before it dials them, so it was made by another node, or
by this one in a line of its book that can't be read, names no realm
or names a provider it no longer asks. A refusal that machine itself
sends back reads as an agent's, and names it, so it isn't taken as the
asking node's own: `osprey refused the run:` and its why. A worker
machine whose hello doesn't say `plain_runs` would drop who asked and
run the person's command through its login shell, profile and all, so
the run is never sent there: it is refused before it goes, saying that
machine's mycelium is too old to run the person's command without its
home's profile and tools. The
run says `"asked_by": "Person"`, which only a node says: one an asker
puts there without naming a machine it comes from is cleared. That
machine runs it through `/bin/sh -c`, never the login
shell, so no profile of the home the agent wrote runs before it, and
takes every folder of that home off its path, by name or by where it
leads, before the kit's tools go first, so nothing the home holds
shadows its command: one found only there isn't found, and for a name
with no slash the run says so on its error output, naming the path it
had and the folders it took off the path it was given, and ends 127, as
the shell would. A program found that ends 127, as one does that runs a
program it doesn't find, may have looked for a tool only those folders
held, so where any were taken off, the run says the path and those
folders after it ends, and ends as the program did. The agent runs as
the run's own user, who can write folders outside the home too, so a
folder that user owns or can write goes as well, and so does one under
a folder it owns, or can write without the sticky bit, up to `/`, since
it could rename the folder away and put its own in its place: `/tmp`
goes, though a folder under it that another owns and the user can't
write stays. On a Mac, Homebrew's `/opt/homebrew/bin` belongs to the
user, so it goes too. Whether the user can write a folder is read from
the folder's owner, group and mode: it can where it owns the folder and
the owner may write, where the folder's group is one it is in and the
group may write, where any account may write, and where access(2) says
it can, as an access list may grant, and root can write every folder.
No answer of access(2) alone keeps a folder: a fence that binds a folder
read-only makes access(2) say no, though the same user writes it
outside the fence, so a fence can only ever take more folders off the
path, never fewer. The node's own mycelium, named by where it is so the
path it judges never finds it, judges the path before the command
runs, as the hidden `mycelium kept-path`; where it can't run or answers
nothing the shell can read, the run doesn't start, and ends 126 saying
its path went unjudged. Each folder kept is named by where it leads,
one that can't be entered, which may not be there yet, goes, and a path
left with nothing is `/usr/bin:/bin`, never empty. The node starts the
run, and any fence launcher before its shell,
without the variables that load code as a
program starts, which the node's environment could name in the home:
`LD_PRELOAD`, `LD_AUDIT`, `LD_LIBRARY_PATH`, `GCONV_PATH`, the five
`DYLD_` ones, `BASH_ENV`, `ENV`, `NODE_OPTIONS`, `NODE_PATH`,
`NODE_COMPILE_CACHE`, `OPENSSL_CONF`, `OPENSSL_MODULES`,
`PYTHONPATH`, `PYTHONHOME`, `PYTHONSTARTUP`,
`PERL5LIB`, `PERLLIB`, `PERL5OPT`, `RUBYLIB`, `RUBYOPT`, `GEM_PATH`,
`GEM_HOME`, `LUA_INIT`, `LUA_PATH` and `LUA_CPATH`, each of those three
also as Lua 5.2, 5.3 and 5.4 name it, as `LUA_INIT_5_4`, which Lua reads
before the plain one, and `JAVA_TOOL_OPTIONS`, `JDK_JAVA_OPTIONS` and
`_JAVA_OPTIONS`. Perl reads `PERLLIB` only where `PERL5LIB` is unset, so
taking one away and not the other would wake it. The list is what the
node takes away, not every way a program may come to
load code. A program that needs one there sets it itself.
The home is the node's own, and the `HOME` its launcher gives
it too, so a launcher that takes `HOME` away or points it elsewhere
leaves neither on the path. `HOME` still names that home, so a
program the command runs that reads its own files from there reads
what the agent left. Each run's journal keeps `asked_by` beside its
`by`. One machine named twice is still one, and this node's own
machine stays the person's whatever the file names. Since any session
may write the file, naming a machine
there only ever fences the person's runs to it, never loosens them,
and never fences them to a machine that is no worker and no agent's
make booked, as the person's own machines aren't. Work that names
none of the workers may go to it though it costs
money, ranked by its room as any machine is, so before a machine kept
lively while it has room, and after one within its ceiling once it is
over a limit. The node marks each one `"held_for": "agents"` as it
places, from its own file, and every other as booked, never from what
the machine says, and a link keeps nothing a machine says of it; a
reader that doesn't know the word reads the machine as booked. A
session the person granted is booked as the person but isn't one: its
starts go to a machine booked for the person, and not named in the
file, only where they name it, never to one an agent's
make booked, and even then that machine is full one session short of
the most it holds, kept for the person, where it says or was promised
a most. A start of its that no machine takes goes on to a make. A
carry asks as its session, which never says whether it is the
person's, so a worker machine another's make booked takes any session
carried there in the agent fence at least, as it takes the person's run:
one that ran unfenced comes back fenced, and the person's own login
still never runs in that worker home. A carry asks each session's start
once that session has ended, though, and a node asks it with no
client where it carries a carry on, so who asks it then reads as the
person, as whoever ordered the carry or as nobody a make knows. So a
start that is word for word the arrival of the newest carry this
node kept of its session, kept within two hours, to the one machine
it names, is placed as the address that carry's line names, its
session's, where that machine is booked for that address and its
asker's own bookings wouldn't take it, whoever asks it, a session
the person granted too; its quest's own trees' arrival is placed so
by such a carry of any of the quest's sessions. An ordered carry's
arrival is held to the cell its words name, never to the person,
and the person's carry's only where the person asks it. The trees'
arrival puts in place the trees no session held and ends, opening
no session, so it takes no session's room: by such a carry this
node places it on a machine that holds the sessions it holds at
most and counts no start placed there for it; and the machine it is
relayed to starts it holding all it may, counting none, where the
machine its words say the trees left relayed it over a link a key
proved, asked, where that relay is an agent's, by the end holding
that node's claim on the machine. Only a machine whose sessions run
as an account apart from its node's has such an end, so one that
runs them as its node's weighs an agent's relay of trees as any
start. So the second start of a whole carry isn't refused the place
its first took, where both nodes weigh it so. The machine holds
such trees to the machine that relayed them and to no carry; the
node they leave holds them to a line of its record of carries,
which fences habit as is said of that record below. A machine that
holds them to no carry bounds them itself: it starts outside its
count the trees of no quest whose trees' arrival runs there, or
begins there outside its count, already, and none while four
trees' arrivals run there or begin there so. Those running are
every hold whose record keeps the words of such an arrival,
whoever asked it and however it was weighed, so fewer than four
may be started outside the count. One past either is weighed as
any start is, and the machine's log says so and why, once an hour
for each quest and cause. A second arrival of one quest's trees
asked while the first begins most often comes to no such
weighing: under the name a carry gives that start it is answered
as the first is, and under none it is refused as a session being
reopened is. Trees
neither node can
hold so, and trees whose words name no quest's id, are weighed as
any start is; and so, at the node
that carries a carry on, are that carry's trees until a start of it
began there: a carry asks the starts of the sessions it told first,
then its trees', then those of sessions it didn't tell, and one of
which nothing began still ends `start-unsent`: where each start
asked before the trees' began nowhere, the trees' is asked of no
machine (A Machine Easing Itself). While the trees'
start runs, its machine's node counts it among the sessions it
holds, so a start asked there meanwhile may be refused as full. The
worker machine a session's own make booked so takes the start of that
session carried there, and of its quest's trees, and no start besides; a
worker machine that another's make booked is opened by no such
line. A carry to a worker machine its session's own make booked and
agent-rooms doesn't name, that the person or an orchestrator asks,
is still refused at its look, before anything is kept; the
node's own is kept, as the session's own is. That places the start
alone: a worker
machine stopped meanwhile is started again, and a machine made, only for
who asks. The log says each start that may be placed so, before
placement decides. The record of carries
is the node's own, which any session on its account can write, so
this fences habit as the booking does.
`agent-rooms` is written by whatever
keeps the shared machines, and any session on the node can write it, so
it fences habit as the booking does; a writer puts a new file beside it
and renames it into place, so a placement never reads one half
written. A file that isn't there names none, and so does one that
can't be read or isn't a plain file, said in the node's journal once
each time that changes; only its first 64 KiB is read. That file is
to be `agent-machines`, and the name moves readers first: a node
reads the file by both names, a machine either names being one,
each read and said of as above; it names a machine in `agent-rooms`,
which every build before it and whatever else keeps the shared machines
reads; and it takes a machine out of each that is there,
`agent-machines` under `agent-machines.lock`, making neither file for a
name to be taken out of. It names a machine in `agent-machines` only
once nothing runs that reads `agent-rooms` alone. A start relayed
from another machine's node makes nothing, since it is pinned to this
machine by name, which no offer meets. The program writes one JSON line,
`{"place", "machine", "until"}`:
where it is, as `--via` names it, the name its node will say for
itself, and when its provider ends it whatever else happens; and, where
it has one, `"called"`, a name a person can say for the machine, which
its `declared` then says as its maker's word. A node from before that
key refuses a line that holds it, the machine already made, so a
program says it only to a node that reads it. A name in a shape that
isn't read leaves the machine made and kept with none, said in the
node's log by machine. The node
dials it as it would `--via PROGRAM:PLACE`, waits up to five minutes
for it to link, places the work again by the machine's own facts, and
starts it there. It lets the machine go, with `PROGRAM release PLACE`,
at `until`, at once when nothing started on it, and once its work has
handed over, but for a machine named in `agent-rooms`. A shared machine
is one cells are packed onto up to the most it holds, so its
first work handing over before the last ten minutes of its time lets
nothing go: its link is dialled again, and the machine is let go once it
has stood empty for 20 minutes, a while long enough that one cell's
work following another's finds it still there. It stands empty while
no session there runs a turn, no start the node placed there is on its
way, no run it handed on there still runs, and its own facts
say in `holds` that it holds no program, such as a build, but its idle
sessions. A shared machine whose facts say nothing of what it holds
never stands empty; a session that ended, is parked, idles unheld or is
out of reach is no work. A start
whose needs a shared machine with room meets goes to it before any make.
Each make and release is kept as a JSON line in `made.jsonl` in
mycelium's folder, `{"at", "made", "realm"}` with the machine, its
place, shape, provider, `until`, hourly cost, what it is `called` where
its make said, the `sessions_at_most` its
offer's `declared` promised, where it promised any, and its `marks`, the
`reach` and `taints` that `declared` named, and
`{"at", "released", "realm"}` with why, so what was made and for how
long can be summed. Every realm's node on the machine keeps the one
book, so each line names the realm whose node kept it. A node started
again links each machine its realm's lines say is made and not let go,
where it still asks the provider that made it, at its path or built
again into the Nix store (the same path past the store's hash), and
books as let go each whose `until` has passed as it starts. A line
naming no realm, kept before lines named one, is never linked again.
A start whose providers make nothing says why: each machine's and each
offer's reasons, and each program that couldn't say what it offers.

A node learns that a machine it made is stopped or gone from the way
in to it, as it dials. Between dials the program that made the machine
says what it did, once, at the node's own socket, a maker's word:
`{"MadeSaid": {"place", "said", "by"}}`, as `mycelium made --by WORDS
-- PLACE stopped|started|released` asks it. `place` is the place the
make's line gave, one line of at most 200 characters, written after
`--`, where every word is a place or a word said, whatever it opens
with: that is the one shape a refusal and the command's help name.
A program that writes it meets one of three ends. Its word reaches
the node, which answers as below. Or a help flag stood beside
another word of the command's, as a place of `-h`, `--help` or a
cluster of short letters that opens with `h` does where it is
written bare: nothing is printed, no node is asked, and the command
ends 64 in one line that ends on that call. Its help is printed,
and it ends 0, only where `-h` or `--help` is its one word. Or the
word after `--by` was a flag of the command's or of mycelium's, or
`--`, or there was none, as in `--by -h`: no node is asked, and the
command ends 64 in one line that ends on `mycelium made --by=WORDS
-- PLACE SAID`, the call that joins them, in which words are words
whatever they open with. The command reads a place written bare as
well, with `--by WORDS` before or after it: written so, a place
that is a flag of the command's or of mycelium's, a cluster of its
short letters or `--` is read as that flag and ends 64 with no node
asked, a long flag joined to its value by an equals sign among
them; a dash before letters that are not all short flags, as
`-ojson` or `-o=json`, is a place. `said` is
`stopped`, `started` or `released`. `by` is who or what did it, in the
maker's own words: one line of at most 200 characters once the blanks
at its ends are gone, holding no character a log line writes as an
escape (a control character, a line or paragraph separator, a format
character), refused where it is empty and where it ends as the words a
node says itself of a machine that runs still, `(mycelium hold-off)`
and `its link is let rest`. The node answers `{"MadeSaid": {"kept",
"words"}}`: `kept` says whether it kept the word, and `words` is one
line a person reads of what it did with it. It keeps the word in the
records the way in's words are kept in, and in no other. `stopped` is
the stop a machine's record reads, `by` its words, and the node lets
go of what it held of the machine's sessions, as at a way in's word,
where no link holds the machine. `started` clears a stop kept and has
the make dialled: at once where nothing keeps it linked, and once
however often it is said before that dial has the make kept linked;
where this node is itself asking the make's provider to start it, the
word dials nothing, that asking dialling the make once it ends, well
or not; where this node is itself letting the make go, the word dials
nothing; where what keeps the make linked runs still, that dials it as
its wait ends, 60 s at the most where the machine linked ever and 600
s where it never has, and where one of its dials says the machine
stopped within 60 s of the word, the make is dialled once more, and
once only. `started` of a place the book holds no make standing at
is kept where a way this node keeps reaches the machine there, as
a line of a links file names one made beside the node: the machine
is the one a link over the way this node's provider has to the
place said last. Each way to it is then dialled at once: one whose
way in said the machine stopped is dialled once more, a link let
rest is dialled again, and one waiting out a drawn wait is dialled
early. Each waits 2 s after a dial that fails, for 60 s from the
word or until a link to the machine stands, four machines so at a
time (A Link). The word
moves no record, so the machine reads as that dial says, and keeps
no way for its asker. `released` has the book keep the make
released, its why
`its maker says it is released (BY)`, and the machine leave the
realm's machines, where nothing keeps the make linked. `kept` is
false, and nothing is refused or lost, since the way in says the same
at its next dial: for `stopped` of a machine a link holds, which reads
as that link says, of one that declared nothing, which reads out of
reach, and of one whose record isn't there or can't be written; for
`released` while what keeps the make linked runs or a dial of the make
is on its way, which writes the book itself once a dial says the
machine gone, and while this node is itself letting the make go, which
writes the book as the make's provider answers; for `released` said
once more, by whoever asks, where no make stands at the place, no line
cut short may hide one there and the newest line this realm's book
keeps of the place is a release (another realm's make kept whole at
the place is no part of that reading; a line cut short before it
says its realm may hide this realm's make, whichever realm wrote
it, and another realm's release ends no doubt here), the book
saying so already, in words
that name the place and no machine; for `started` while
this node is itself letting the make go, and for `started` of a
machine made beside the node that a link holds, nothing
more being dialled; for `stopped` and `started`
where a later make of the machine's name stands at another place, in
the book or booked, a release of such a make being kept in the book
alone, the later make's machine as it was; and for `stopped` of a make
that stands under the name of the machine that keeps copies of the
quests this machine shares, a release of such a make being kept in the
book alone. A word is refused, in words that end on what its asker can
do: where the place or `by` doesn't read as above; where the book
holds no make standing at the place, a release said once more and a
start that a way kept takes up, as above, apart, so a place the
book never held is refused whatever is said of it, a start among
them where no machine is known at the place, no way kept
reaches that machine or its name is the one of the machine that
keeps copies of the hyphae this machine shares, or
can't be read; `started` of a
make whose time is up, whose provider the node is not declared to ask,
or that stands under the name of the machine that keeps copies of the
quests this machine shares; and `released`, where it would be kept,
from any but the person or the session the make was made for. Who asks
is judged as a make's asker is, above: by the session the kernel and
pi's records prove the asking process runs under, never by what the
asker says of itself, and an agent they prove no session for is
refused. `stopped` and `started` are taken from any asker at the
node's own socket, whom its log names: a stop said of a machine that
runs still stands until its next link, which puts the machine back as
it says itself and its sessions as it tells them, and a start only
clears a stop and dials. The node asks for no such word and waits on
none. A maker's program says each act once, a start or a release this
node asked of it among them, which moves nothing a second time; the
command gives the node 2 s to take its connection, then what is left
of them to take the word and the same again to answer it, 4 s at the
most. It ends 0 where the node answered, kept or not, 1 where it
refused, and 75 where it answered nothing in that time: its program
may then say the word once more, at once, so twice at the most, and a
word left unsaid is said by the machine's way in when this node next
dials the make, which is at this node's next start where it keeps no
link to it. A worker socket takes it as it takes any ask it doesn't
know, and no link carries it. What a way in says its machine stopped
by, at a dial, is kept to its first 200 characters too.

A machine made reaches `world` and carries its taints as its make's
line marks it, from the node's own book, whatever the machine says
later, since a machine may say anything of itself and only its maker
knows it was made to reach world. No other machine reaches `world`,
whatever it says, so only work naming world lands where the maker's
world taint is, and world work lands only where the maker said world
is. A machine its maker marks as reaching `world` carries the world
taint too, whatever taints its marks name. A machine whose make's line
can't be read never reaches `world` and carries a world taint, so
nothing unmarked lands on it either: it fails closed, and one that ever
carried the world taint keeps it until it is let go. A machine given
by `--via` is marked from the node's own command line,
`--via-marks PLACE=MARKS`, MARKS in the shape of a make line's
`marks`, such as `sandbox-1={"reach":["world"]}`, as the person's
configuration wrote it; a `--via` with none is read as a machine not
made here, and a `--via-marks` naming a place no `--via` dials stops
the node starting. Beside its marks, MARKS may hold `costs` as an
offer says them, `"costs":{"hourly":"0.12","currency":"USD"}`, for
a machine made by hand, which no line of the book keeps; costs that
don't read as an offer's stop the node starting too. The marks are
kept by the name the machine says for itself, which its link holds it
to: a made machine's provider names it, and a `--via` machine's first
hello does. A node started again reads its marks again from its book
and its command line, and the world taint with them, but that a
machine once carried the world taint lasts only in the node's memory:
a taint a machine said of itself, or one a doubt since cleared gave
it, lasts only until a restart, which loses nothing, since such a
machine never reaches `world`.

A node started with `--vias-taints FILE` gives the machines it links
with taints beside their own, read again at each placement, so a
machine may be kept from work, or let back to it, without the node
starting again: a `MACHINE KEY WHY` line each, MACHINE the name the
machine says for itself, WHY optional, blank lines and those starting
`#` passed over. Each line's taint is `never`, so work that doesn't
tolerate KEY never goes to MACHINE, as `--tolerate KEY` on a start lets
it. A line whose third word is `prefer_not`, as
`MACHINE KEY prefer_not WHY`, is the one other: its taint only prefers
not, so MACHINE refuses no work, weighs as any machine a `prefer_not`
taint is on, and where KEY is `cordoned` is chosen after every machine
ranked alike that isn't cordoned. A node from before the word reads
such a line as `never`, taking the word as the start of its WHY.
Neither widens where work goes, and a line naming a machine alone
gives nothing. It is given after the
maker's marks, which it never changes. A machine the file names that
said nothing of itself is held out of reach instead, taking no work
while the file names it, since a carry takes a machine that says
something as the person's own. The file is refused as `--vias-file` is:
where it isn't a plain file, a user other than the node's or root owns
it, or its group or anyone may write it, judged on the file it opened.
What a read adds holds at once, but a taint lifts only once two reads
running don't give it, whatever else changed, as a links file's line
goes. Placements may read it moments apart, so that guards little
against a file written in place: write it whole, by renaming a new file
into its place, so no read finds it short. A file refused, or one that
can't be read, keeps the taints held, so a slip keeps work where it was
kept; before any read of it could be taken, as when the node starts on
one refused, no work goes to another machine, and none is made, until
one can. A file taken away gives none, which is how its taints are
lifted, so its folder is held to the same owners, and may be written by
others only where it is sticky; a file gone from any other folder is
refused, as is a link left pointing nowhere. Each change in that, and a
file not there, is said in the node's journal once. A node older than
the flag refuses to start with it.

The node holds its own makes to a budget it reads from a plain JSON
file named by `--makes-within FILE`, read again at each make, so it may
change as the node runs,
`{"REALM": {"machines_at_most": N, "usd_an_hour_at_most": "D"}}`,
either limit left out for none. The machines counted are those the
realm's lines in this machine's book say are made and not let go, with
the node's makes under way, and their hourly costs summed in dollars.
A `--via` machine whose `--via-marks` give it costs counts too, once
its first hello names it, unless a make of that name stands, so a
machine both made and dialled counts once, and a refusal says how many
it counted so. A `--via` machine with no costs counts nothing.
So the budget bounds each node of the realm, not the realm as a whole:
a realm whose nodes on several machines each make may make up to it on
each. A make that would pass either limit is refused, saying which
and the counts, and waits for room as a start short of room does, up
to a minute, taking room a machine let go frees. A make whose line the
book can't keep counts against the budget until its `until`. A
`--makes-within` file that isn't there, can't be read, doesn't read as
a budget or names none for the realm, a book that may hide a make, or
a cost not in dollars against a limit in dollars refuses every make at
once, so a budget can't fail open. With no `--makes-within`, makes stay
unbounded, said once in the node's journal: no cap was asked for. The
journal says once each time why makes are refused or unbounded.

An agent starts sessions within limits the node keeps, so a cell gone
wrong can't start without end. Each start an agent asks counts toward
the nearest session claiming the asker's process, by its address, and
toward every agent's starts through the node. A pi host's sessions
all claim its one process, so there it counts toward the one the
asker names in `PI_SESSION_ID`, if it is among them, and otherwise
toward the agents of no known cell, who share one cell's number, as
on a Mac, whose `ps` won't say it. An agent sets its own environment,
so one on a host may name another of its sessions and charge that cell
instead. A claim on the node's own process counts for none of this,
and marks no asker as running below a session: a worker machine's node
writes each session's presence and names itself its owner, though no
session started what the node starts, a link it dials among them.
A start another machine's node relayed for an agent no cell is
charged for counts beside that machine's relays alone, a cell's
number of their own, where the link's key proved the relay and the
link's own end asked it: a process that may speak as a link's end
and holds this node's claim on that machine, as the kernel says of
it, on a machine whose sessions run as an account of their own.
The node that read both keeps it on the
start's line as `relay_proven`, and a refusal then names the agents
of no known cell `relayed from <machine>`. Any other relay names a
machine its asker chose, so it counts with the agents of no known
cell, as does a line that says `relay_proven` of no machine, and so
does every relay where sessions run as the node's own account or
the kernel's own folder doesn't tell the machine's processes. So one
busy worker machine spends no other's number, though three may spend
what a fourth would start by. Every start no cell is charged for,
the relays counted by machine and the agents of no known cell
alike, is held to 480 an hour together, three cells' whole numbers:
one past that is refused, saying how many `agents of no known cell
started` through the node, `counting those each machine beside it
relayed`, and that `together they start at most 480 an hour`. So of
the 640 that bound them all a cell's number is left for the cells
that live on the machine.
In any hour a cell starts at most 160, the agents no cell is
charged for at most 480 together
and every agent together at most 640, and one past any is refused,
saying which. A claim proves nothing, so the 160 are a cell's fair
share, and the 640, with the ended sessions below, the bound no agent
gets round. A start counts whether it
started or failed, since a failed one may
still have spent, and so does one still starting, so starts asked at
once can't pass the limit; a refused one doesn't, nor one relayed to
the node and refused there before anything began: placed elsewhere,
not taken now, or not to be begun for want of a launcher, a starter,
a home, its folder or leave to begin at home. The person's own
starts are never counted or refused. An agent's first start in the
hour that brings back a session the node knows has ended, on the
machine it ran on, counts toward neither, up to 768 through the node
in the hour, so every session a restarted machine held comes back at
once; past that, each counts as new work. A node knows only its own
machine's sessions as ended, since another's presence goes when it
ends, so a wave is asked of the restarted machine's own node. One
naming no machine stays on the session's, and one naming no folder
begins in the `cwd` its last presence said, where that folder is
still there, so pi opens it in its own project; one naming another
machine or another folder is new work there, and counts, since pi
takes its project from the folder. One naming no machine goes to the
session's whether it counts or not, since pi finds its log only
there. It is pi itself, named bare or under
`/run/current-system/sw/bin/` or `/etc/profiles/per-user/`, with no
word but `--session` and the session's id, so no prompt or flag gives
it new work, nor a file an agent wrote; never `--session-id`, with
which pi begins a new session under an id it finds none of. A bare
`pi` is the one the login finds, so it fences habit alone, and each
ended session once an hour through each node, and the 768, bound what
it hides. A second bringing back the same one within the hour counts
as new work, unless the first failed, which brought nothing back.
THE NODE'S OWN BRINGING BACK of a session that stood on its machine,
after a carry of it failed with nothing started or after a boot, is
booked as that session's resume whether or not a row of the session
stands, and is held to the 768 alone: its second in the hour counts
toward nothing either, since no asker chose it and the session stood
there until its carry or the boot closed it. The book tells it by
words it keeps already: a line that says `resumes`, came by no link,
is shaped as no carry's arrival, and says `left_started_by` or
`left_with_no_starter`. Past the 768 it
counts as new work still, and one the limits then pace is asked
again by the node itself once they have room, where it was
bringing a session back after its carry failed (A Machine Easing
Itself); a boot's return the limits hold is asked again as
section 14 says. An
agent's start bringing back a session on its own machine while
another start of it is going, or within two minutes of one that
didn't fail, counted or not, is refused, and kept as refused, as is
one parked with a holder a steer would wake, which wakes it instead,
and one whose holder already waits in the node's queue for its turn
to come back or runs it, since each would open the session's log
twice. A turn ends as the session is heard from or after a minute.
This guards only while the node holds the session as ended, not
against a holder asking its turn after the start or starting with
no node to ask, only for a start asked of the session's own node,
and only for a start in the form above
naming the session's whole id: one relayed from another node isn't
judged so, and one naming the session otherwise, with a prompt, a
flag or its file, counts as new work and isn't refused for this.
One whose id begins another session's known on its machine counts
too, since pi may open that one instead, and is still judged by the
one it names. Once its pi says it runs, nothing here refuses a
second. A
park is judged as a wake judges it: of this boot where both the
machine and the presence name it, or where either names none, and
with a holder here still running. One from an earlier boot, or whose
holder has gone, comes back by a start. An ask again under the same
name is answered the first start rather than refused for it, and the
person's own start is never refused. An id beginning
`-` is never one, and one running or on a machine out of reach is
never brought back. A
start past the limits with room again within a minute waits for it
and goes through; one further off is refused, saying in how many
minutes and at what time there is room, and that it goes to the
agent's orchestrator as a finding, since pacing is never the person's
to lift. The person stops the agents' starts asked of a node in one
act, `mycelium starts stop`, which holds through a restart till
`mycelium starts resume`, and while whether it stands can't be told;
an agent asking either, or the list, is refused. The stop is
`starts.stopped` in the node's state folder, so an agent able to
write there could lift it, as it could stop the node. The stop and
its resume go on to each worker machine a link there reaches
(`"StartsOf"`, below): the asks are begun as the word is done there, and
the person's answer waits on none of them, naming each as `rooms`
and how the stop stands with it. Every start,
refused ones too, is kept in `starts.jsonl` beside `runs.jsonl` as a
JSON line, `{"at", "by", "started_by", "folder", "program",
"resumes", "reopens", "carried", "left_started_by",
"left_with_no_starter", "arrival_matched_no_carry", "arrives",
"machine", "held",
"relayed_from", "relay_proven", "arrival_kept", "failed", "refused",
"title",
"owner", "quest",
"sprouted_from", "made_by", "asked", "unattended", "rehearsal",
"fed", "session", "ended"}`:
`at` in milliseconds, `session` the ids of the sessions that named
the hold it landed as, as the paragraph after this one says,
`ended` how the hold it began ended where no session named it, as
the paragraph after that one says,
`unattended` true where the start said nobody attends
its session or this node said so of it itself (see `"Start"`), and
left out of every other line, so one an older node wrote, or wrote
again, says none, `rehearsal` true where the start said its session
is a rehearsal or this node said so of it itself, and left out of
every other line likewise, `fed` what this node was fed where it
asked the start itself, a cell for a desk that had none (Receptors,
Feeding),
which no ask can say and a relayed line never keeps, `asked` who
its maker's node said asked it, kept of that machine's relay, or what
this node said asked a sprout it counted for a session of its own,
with how the asking hold stood, or for the person by a surface it
proved, with that surface, and of no other start (see
`"Start"`), `sprouted_from` the hold
here whose session sprouted it through the worker socket (The Worker
Socket),
`started_by` null for the person's, `relayed_from` the machine whose
link relayed an agent's start counted here, which alone may end it
for its starter, `relay_proven` true where that link's key proved
the relay and the end holding the node's claim on that machine
asked, said of an agent's start alone, since the person's relay
counts toward no number, `arrival_kept` true where the node that
relayed it said it kept the carry the start is the arrival of, kept
as a start's `arrival_kept` below says and left out of every other
line, `resumes` the id of the session it brings back
uncounted,
`reopens` the id of the session it brings back, counted or not,
`carried` the id of the session a carry takes uncounted, as below,
`left_started_by` the cell the book of the machine a carried session
left names the starter of its hold there: this node's book's own
reading where the carry leaves this machine, and the relaying node's
word, kept as a start's `starter` below says, where the carry arrives
here; and, of the start by which this node itself brings back a
session whose carry it carried on failed, the cell that carry's line
kept; the book then names it as the starter of that start, as below,
`left_with_no_starter` the id of the session a carry's arrival
asked here brings in, or such a start of the node's own brings
back, where the node read no starter of it off the line it kept of
that carry, written of no other start, only where it is so and
only by a node that keeps it, so a line an older node wrote again
says none; the book then names no starter of that start, as below,
`arrival_matched_no_carry` the id of the session an agent's start
asked here has the shape of the arrival of, where this node kept a
carry of that session from its machine and the start is the arrival
of no carry it kept; the book names no starter of that start
either, as below, and the word says nothing of who started the
session,
`arrives` true where the node read the start's command as shaped like
a carried session's arrival, whoever asked it and however it counted,
which only a node that keeps it writes, so a line an older node wrote,
or wrote again, says none,
`program` the command's first word alone, so no argument is kept,
`failed` the node's reason alone, before the words naming the command,
and the rest only where they apply. The node reads it again as it
starts, passing over a line it can't read, and holds the newest 2,048,
never letting one go within the hour that counts or brings a session
back; once the file has
grown by 8 MiB and doubled since, it writes it again from those.
A start let go for room is held on beside those 2,048, and written again
with them, where it is the newest of its hold: it alone says who asked
for the session in that hold, what it is called, whose work it does and
who may end it, so a cell started in the morning keeps all of these
however many starts the node takes after. What the book counts, lists
and lets go for room is as it was. Such a line is kept while a session
the node holds names its hold, whatever its state, one out of reach or
ended too, or the hold is held on the node's own machine, which the node
tells the book each time it judges the sessions, and for a day after the
hold was last started or named: so a link that is down starts no day, a
hold nothing names keeps its line a day and no longer, and one judgement
that came up short loses no line. It goes at the first judgement past
that day; one dated over an hour ahead is taken as long ago, as the
hour's count takes it, so only a session naming its hold keeps it. It
stays past the day while an older start of its hold is within the 2,048,
or that one would be read as the newest of the hold again. Nothing held
so goes within an hour of the node's first judgement, since a node
started again knows of no naming before it and each link needs a while
to bring its machine's sessions; a hold nobody names by then gets no new
day. A node that judged nothing for a day or more, as a machine asleep
does, holds no naming fresh enough to keep a line by, so it lets nothing
go for an hour again. A shorter sleep is read as none, so an hour slept
through is spent: the first judgement after it lets go a start over a
day old whose hold no session has named to this node yet. Within such an
hour the book holds so what its
file held and what was started since, however many, so a node that is
never up an hour lets none go; past it at most 40,960, far past any
count of living holds a node has had: over that, those whose holds were
started or named longest ago go at the next judgement, a start dated
over an hour ahead taken as long ago here too, down to 35,840, and the
log says how many, opening `the book of starts held more starts past its
bound than it may`; the file is then written again at the next start
kept, whatever its size, so a node started again reads none of them back
to let go and say a second time. A writing that fails is tried again
only once the file has doubled, as any is, and a node started again
before then reads them back and says so again. Where the first judgement
past such an
hour lets any go, the file is written again at the next start kept if it
is over 8 MiB, and not only once it has doubled: it may have been
written within the hour, with every start read back. A naming is kept
only of a hold the book has a line of, so what sessions name grows
nothing. A start held so is the newest of its hold whatever older start
of the hold the book still holds within its 2,048, as an agent's that
counts within the hour outstays the person's after it: the person's is
the one read, and a book written again and read back reads it so too,
and holds within its 2,048 what it held, but for agents' starts that had
left their hour: a reading can let go one that still stood, or leave
within one that had gone, the oldest of the person's going past the
2,048 or coming within in its place, and no hold's newest start is lost.
Of two machines' holds under one held id, the later dated start is the
newest, and of two dated alike the one whose machine's name sorts last,
wherever each is held, so the machine an end goes to never moves as a
line goes for room. Which machine relayed a hold's start, and so may end
it from afar, is read of that machine's hold alone, whatever another
machine holds under the id. The day and the hour are read from the
node's clock,
as the hour's count is, so a clock set forward spends both at once, but
for one set a day or more ahead, which is read as a sleep and settles an
hour again. One set back over an hour leaves every naming dated far
ahead, and each goes as a start so dated is taken, so that too is read
as a sleep and settles an hour again, and a hold nobody names within it
gets no new day.
A start
dated up to an hour ahead of an ask counts, as a clock set back leaves
it; one further ahead doesn't. `mycelium starts` prints whether
starts are stopped, the newest 100 and, where the person's stop
there has to do with any, each worker machine and how it stands with it
(`rooms`, under `"StartsOf"`). A start counts on the node an
agent asks, wherever it is placed, and only that node's book says who
started it, so each machine's node is stopped on its own, a worker
machine's at the word the person's stop where they work sends it. A
start relayed from another machine's node through the person's link is
that node's to count, book and stop, so the machine it runs on does none
of these again; one relayed by an agent is counted, booked and stopped
there as that agent's own start.

A start's ask names no session it begins, since a new pi makes its
own id, so the book learns it from what names the hold. Each time
the node judges the sessions it tells the book each session it
holds a presence of, by its id, and the machine and hold that
session names. A session is kept on the newest start of the hold it
names, where the book holds one, as that start's `session`: a list
of ids, the newest named first, eight at the most, since a program
held may begin a session anew without leaving its hold. The hold a
session named first is the one it is kept on: a start of another
hold it names later keeps it only where that start says `carried`,
`resumes` or `reopens` of it, since a presence is its writer's word
and those three are the book's own. A later naming no start keeps
is said in the log once of each session while the node holds its
presence, SESSION being its id in quotes with each control
character escaped: `the session SESSION names MACHINE's hold HELD,
and this node's book of starts keeps it on a start of MACHINE's hold
HELD, which it named before, and on no start of MACHINE's hold HELD,
whose newest start doesn't say it brought SESSION in or back.
Nothing was changed: SESSION is found by the starts that keep it
and by those of the hold it is asked in. This is said once of each
session while this node holds its presence.` A presence whose
process has gone, and that doesn't say it is parked, names no hold
to the book, since whatever has its number by then is another's.
Where the
start keeps eight, the session takes the place of one of them the
node holds no presence of at that judgement, the one named longest
ago among those. A start that began strict lets go of none, in the
book and from a line read back, so a session it keeps reads as
strict for as long as the book holds that start. A place is also
taken of a live session whose machine is
out of reach in that minute, and one let go so is learned again by
nothing, since it names another hold by then. An id of no
bytes, or of more than 128, is kept nowhere. The file says each
naming once, on a line of its own appended as a start's is,
`{"names": {"machine", "held", "session"}}`, so no line kept is
written again for one; one that took another's place says whose,
as a fourth key, `"in_place_of"`. Read back, such a line adds its
session to the newest start of that machine and hold above it in
the file, first taking off that start the id its `in_place_of`
names, and is a plain naming where the start doesn't keep that id;
one with no such start above it is passed over. A file written
again says each start's sessions as its `session` and holds no such
line. A node from before this line passes it over as a line it
can't read, and a file that node writes again says none of them.
Where the line can't be appended the log says `a session's naming of
a hold isn't kept in FILE: ERROR. The start keeps it while this node
runs, and the file says it when it is next written whole`. A
ninth session that names a hold whose eight the node each holds a
presence of, or whose start began strict, is kept nowhere, and
the log says so once of each hold
while the node runs, NINTH being the
session's id in quotes with each control character escaped, and
HERE the node's own machine: `MACHINE's hold HELD is named by the
session NINTH, and HERE's book of starts keeps eight sessions for a
hold and keeps these eight for it already. NINTH is found by no
start of this book once it runs in another hold, until HERE brings
it in or back. This is said once of each hold while this node
runs.` A start that keeps a session has its hold count as named,
as above, at each judgement in which the node holds that session's
presence, on whichever machine and naming whichever hold or none.
So the start that began a session a worker machine's node carried
on to another machine stands past the 2,048 while the node holds
that session's presence and a day after, among the 40,960 at most
that are held so, and goes with them where those are over. By these
the ask of a hold that reads as here finds a session ([A Hold That
Reads as Here](the-socket/hyphae.md#a-hold-that-reads-as-here)).

A cell that asks for a cell is answered as the holder holds, before
any session stands in that hold, and a naming's line says neither
when nor the address its session goes by. So the first session the
book keeps as naming a start's hold is kept on that start as its
`first_session`, `{"session", "address", "at"}`: the session's id,
the address its presence goes by, and `at`, when the book was told
of the naming, in milliseconds since the epoch, which is not when
the session began. The address is that presence's own word, as is
the quest the telling below names, and neither proves anything. It
is kept once a start: of a start that kept no session before that
judgement, by the first session the judgement tells the book of
where more than one names the hold, and only where the node holds
an address of that session that could be one, 1 to 32 letters and
digits. A start that keeps a session already gains none, so no
start a node from before this wrote that a session named says one.
The file says it once, on a line of its own appended as a naming's
is, `{"first": {"machine", "held", "session", "address", "at"}}`.
Read back, such a line says the first session of the newest start
of that machine and hold above it in the file, where that start
says none, and one with no such start above it is passed over. A
file written again says it as its start's `first_session` and holds
no such line. A node from before this line passes it over as a line
it can't read, and a file that node writes again says none of them.
Where the line can't be appended the log says `the first session to
name a hold isn't kept in FILE: ERROR. The start keeps it while
this node runs, and the file says it when it is next written
whole`. As its book keeps one, the node that was asked the start,
and no node the start was relayed to, tells the cell that asked for
it, where the start began new work and its line names a cell as its
asker: once, as a finding, `ADDRESS stands on MACHINE as the cell
you asked for, "TITLE": held there as HELD, in QUEST, N s after you
asked at HH:MM:SSZ.` `, "TITLE"` is said where the start named
one; `, in QUEST` where the session's presence says a quest that
could be a quest's id; `under what is no id` in place of `as HELD`
where the hold could be no hold's id; N is the whole seconds from
the start's asking to `at`; and the time is when the start was
asked, in UTC. A start the person asked, one that brings a session
in or back, and one whose line names no cell as its asker tell
nobody: the `start` kind's record says the same of each ([The
Daemon
Interface](the-socket/the-daemon-interface.md#the-daemon-interface)).
Where the finding can't be sent the log says `ASKER isn't told that
ADDRESS stands on MACHINE as the cell it asked for: ERROR. The
start's record says it, and nothing sends this again`.

A start is answered the moment its holder holds, so a program that
leaves a moment later ends a hold no session ever named, and
nothing else this node keeps says that it began or that it went.
So the node tells its book each hold it began on its own machine
whose holder ended, and the book keeps how on the newest start of
that machine and hold, as that start's `ended`, where that start
wasn't refused, keeps no session and says no end yet: `{"after_ms",
"exit", "signal"}`, `after_ms` how long after its holder held it
the holder ended, in milliseconds, `exit` the code its program left
with, and `signal` the signal that ended it, said where no code is.
Both are read of the outcome the holder kept of the hold, and where
it kept none, of how the holder itself ended; one that wasn't read
is left out. A start whose hold a session named keeps no `ended`,
since that session's own end tells of it, and the first end kept of
a start stands. The file says each end once, on a line of its own
appended as a start's is, `{"ended": {"machine", "held",
"after_ms", "exit", "signal"}}`, so no line kept is written again
for one. Read back, such a line says the end of the newest start of
that machine and hold above it in the file, by the same rule, and
one with no such start above it is passed over. A file written
again says each start's end as its `ended` and holds no such line.
A node from before this line passes it over as a line it can't
read, saying nothing of it in its log, and a file that node writes
again says none of them. Where the line can't be appended the log
says `how a hold a start began ended isn't kept in FILE: ERROR. The
start keeps it while this node runs, and the file says it when it
is next written whole. This is said once until the file is told one
again, and the log then counts those it didn't say`, once for each
time the file turns so and never once an end, since holds may end
as fast as a session begins them; the first such line the file then
takes has the log say, where any went unsaid, COUNT being how many,
`FILE is told how a hold a start began ended again. Not kept in it,
and not said in the log, since the one that was said: COUNT. Each
start keeps its own while this node runs, and the file says them
when it is next written whole`. A holder
may end before the node has kept the line of the start that began
it, so an end told of a hold the book holds no start of is held
while a start is still landing, sixty-four at the most, the oldest
going first, and is said on the line of the start that lands as
that hold, as that line is first written; once no start is landing
each is let go. One that goes first is said nowhere, and its start
reads as if its hold still stood. A holder outlives its node, and
only the node that began a hold is handed its holder's end, so a
hold may end with no node to be told: while none runs, or once
the node that began it was started again. A node started again
therefore names, at the first judgement of its sessions, each
hold on its own machine whose newest start wasn't refused, keeps
no session and says no end, and asks of each once, at the first
judgement that finds its holder no longer runs. For a hold that
ended while no node ran that is the first judgement; for one
that still ran it is the judgement made as the hold's record
goes, which the node watches for, so it waits on the holder and
on no clock. Where that holder kept an outcome that reads, the
start says its end as one told: `exit` or `signal` as the outcome
says them, and `after_ms` how long after the hold began it
ended, by the outcome's own two times, so no end is said where
either doesn't read. A holder keeps its outcome before its
record goes, and keeps it seven days. The holds are named once,
by the book's lines alone. Known wrong: a start this node
relayed to another machine's node ends there, and this book is told
nothing of it; a holder that ends keeping no outcome, as one the
machine kills does, has its hold say no end where the node that
began it was started again; a node that can't watch the folder of
its holds asks of a hold that still ran only at its next
judgement after the holder is gone, which waits on a presence
changing; a session
that named the hold and
is gone again between two of the node's judgements is read as none;
a hold begun again under an id the book holds a start of, and ended
before its new line is kept, is read as the older start's; and
where the file took a hold's end and not the line of the start that
began it, that end read back is said of an older start of that
machine and hold where the file holds one, and of none otherwise.

A session an orchestrator's carry takes to another machine begins no
new work there, so on the node that ordered the carry its start counts
toward neither limit, once an hour
for each session, sharing the 768 with the sessions brought back. The
node asked judges it so only for a start counted toward the very cell
that ordered the carry, word for word the start the carry gives its
session, and matching the newest carry of that session this node kept
in `carries.jsonl`, ordered from here within the hour, in that quest,
by that cell, to the one machine the start names, for the same reason.
The quest's own trees, which arrive as a session named for the quest,
match the newest such carry of any of its sessions. The carry was
proved as it was ordered, so only the sessions a cell was proved to
orchestrate start uncounted, as each carry arrives. The cell a start is
counted toward is still the asker's fair share, never proved, so an
agent naming the orchestrator's session could spend that session's free
start, though only on the very start the carry gives it. Its line in
`starts.jsonl` names the session, or the quest, as `carried`. A start
relayed from another node is judged as before, so a carry to a machine
where no person works counts each arrival on that machine's node. A
node older than this reads a `carried` line as a counted start, so one
rolled back counts those for the rest of their hour.

A start may carry `once`, the asker's own name for it, 1 to 64 bytes,
as `mycelium start --once NAME` gives it. An asker that heard no answer
can't tell a start that never came from one still landing, so it asks
again under the same name: the node answers that start, landing or
landed, rather than starting and counting another. The name is held
for who the node judged asked and the cell the start counts toward, so
another asker's same name starts its own; agents of no known cell
share one, so a name is best made unguessable, as the harness makes
it, since one that names another's start is answered it, attach words
and all. A start under it that
landed is answered for an hour, as long as it counts; one that failed
or was refused lets the name go, so asking again tries afresh, and
those who joined it hear how it failed. A joined ask is kept on the
start's own line, `"once"` and `"joined"`, the count of asks it
answered, and `mycelium starts` lists the starts still landing after
those that ended. Names are held in the node's memory, at most 4,096;
after a restart, one its book says landed within the hour is refused,
saying which machine holds what it started, since what joins it there
can't be made again. A start placed on another machine goes under a
name of this node's own, from its name and the asker's, so a far node
joins an ask again from here after the link stopped waiting, relayed
as it is: the far node answers a relay under a name it holds with
that start, landing or landed, and starts nothing more, though only
from memory: a relay isn't booked there, so a far node restarted
between a relay and its retry starts a second. One whose
far machine answered nothing after it was asked may still land there,
so for an hour an ask again under its name goes back to that machine,
not placed afresh; its line says `"again": true` and counts nothing,
the first having counted, though the person's stop still holds it. A
far machine that answers it didn't start lets the name go. One
this node refuses before it asks it there again keeps the name
held for asking there again, the hour counted from that refusal. A carry
names each session's start from the quest, the machine and the
session's last start from here, so one taken again after a start went
unanswered joins it, and one carried since starts it again. A node
older than `once` starts each ask; asked again where it went, one far
node that old starts it again, and that start counts nothing here,
as the first counted.

A start a client asks on the node's socket under no name is begun
only while its asker still holds the connection it asked on. An asker
waits only so long: the shell ends its own after half a minute, reads
the holds and begins the session by a holder itself, so a node that
answered later and still began the start left two programs on one
session's log. The node looks at the asker's end last of all before
it begins a holder here, and before it asks the start of another
machine, waiting for nothing; where the asker has hung up, its end
closed whole, nothing is begun and no machine is asked. The start is
kept in `starts.jsonl` as `"refused"`, `MACHINE began nothing for a
start, since its asker hung up before anything began it`, with the
name of the node asked and in one clause, since the book keeps a
refusal's first alone; so it spends none of the limits and weighs on
no machine, and the log says `a start of PROGRAM placed on MACHINE
begins nothing: its asker hung up before anything began it`. An asker
that only ended its own saying still reads its answer, so it is begun
and answered. A start under `once` is begun as before, since its
asker asks again under that name and is answered the one that landed;
so is a start relayed from another node, a sprout's and the node's
own, whose asker is no client waiting on this socket. While this
node still reads the messages its store held as it started, a start
under `once` whose asker hung up is let go unanswered as any ask is
then (The Store): nothing is begun, and its asker's next ask under
the name begins it. One whose asker
hangs up once its holder is begun stands, and `holds` lists it. A
machine made for a start whose asker hung up meanwhile stands as any
machine made does. A node off Linux can't tell the hang-up and begins
each start, as a node older than this does.

A start may carry `title`, what its cell is called on the map in place
of its window's name, as `mycelium start --title TEXT` gives it: one
line of at most 120 characters, with no control character. A node
refuses a start whose title is empty, longer or holds one, as the
command does before asking. Its line in `starts.jsonl` keeps it as
`"title"`, and a start relayed to another machine carries it whole, so
the node that relayed it and the node it started on each name the
session's `title` from their own book once it landed, as they name its
`started_by`; the newest line for a hold says, and one with no title
leaves the session its window's name. A third machine hears the
session's window's name, as the link carries no title. A node older
than `title` passes over it and starts the session as before, its
window's name its title.

A start may carry `owner`, the cell that owns the work, by its
address, as `mycelium start --owner ADDRESS` gives it; a node refuses
one that is no address, as the command does. It is the asker's word
alone, so it proves nothing, and its line keeps it as `"owner"`. The
line keeps `"quest"` too: the quest the session found asking worked
on, as that session's own presence says it, never as the asker does,
so a start no session is proven to have asked, or the person's, keeps
none, as it keeps no `started_by`. A start relayed carries `owner`
whole; the quest is not carried, since the node it lands on judges its
own asker the same way. Each node names a session's `owner` and
`starter_quest` from its own book as it names its `title`, and a third
machine names neither; of a carry's arrival, or of a node's own
bringing back of a session whose carry failed, whose line names the
starter its session left with, it names a `starter_quest` only where
that starter is the cell that asked, since the quest that line keeps
is the asking cell's, and none where the line says its session left
with no starter. A node older than `owner` passes over it.

A start may carry `made_by`, who asked for its cell: `{"cell": ADDRESS}`
or `"person"`, as `mycelium start --made-by ADDRESS` or `mycelium start
--made-by-person` gives it; the command refuses a cell that is no
address, and one start saying both, and `--made-by person` names a cell
of that name. `mycelium fork` gives a start none yet, and `mycelium
sprout` none but where a worker's session sprouts onto a sibling machine
(`--on MACHINE --in ZONE`): the node gives that start its asker's
address itself, as it found it. A line does not say which of the two
gave its `made_by`, so a reader trusts neither further than a word. A
start joined to an earlier one of its name, as `--once` joins it, keeps
what that one said wherever the earlier one landed or is landing. Where
the earlier ask went to another machine that answered nothing, and the
name is asked again there, the node asked books the later ask's line
with the later ask's word, or none, while the machine it landed on keeps
the first's: the two may then name one session's maker differently, and
no answer says so. It is apart from `started_by`, the hand
the node found asking, since a cell that starts cells for others is the
hand of each and the maker of none. It is the asker's word alone, so it
proves nothing, and nothing weighs it: no start is taken, counted or
ended by it, and it is only drawn. A start that is relayed carries it as
said, and each node that books the start, the one asked and the one it
lands on, keeps it on its line as `"made_by"`, a refused start's too,
for as long as its book holds the line; a start the node makes itself,
as a carry's arrival, names none, but for its beginning of a session
again, which says the one the line kept of that session's hold keeps (A
Held Session), and a sibling machine's arrival that names one says more
than a carry does and is refused as such. A
`made_by` that isn't one of the two shapes as written here, one that
says `cell` twice among them, or whose cell could be no address, is read
as none, on a start and on a line alike, where an owner that could be no
address is refused: a start that didn't read would end the link it came
over, for a word nothing rests on. Only one a line's read holds as
nothing at all is a start that doesn't read: said twice, nested deeper
than a line is read to, a number past any kept, or a string that is no
text. One left out names none, and a node older than `made_by` passes
over it, and writes a book it keeps without it. Each node names a
session's `made_by` from its own book as it names its `owner`, in the
shape the start said it, and from nothing a presence says: the newest
line for a hold says, so a hold started again by a start naming none
names none, and a third machine names none, as the link carries none. So
does a session carried, whose arrival is a start naming none, and one
whose line the book has let go. A record naming none says only that this
node's book names none now, never that nobody asked. A record's
`made_by` that a reader can't read is read as none, as a line's is, and
only what a line's read holds as nothing at all is a record that doesn't
read, one said twice among them. `mycelium sessions` prints it with the
record, and the networks' `cell` record says it from its session's (The
Daemon Interface, below). It is no kin of `made-by`, the file in which a
machine keeps the machine that made it: that name is as good as the way
in that proved it, which is a key a hand pinned alone, and `given`,
the ways passed on, the `proven` a link says of a carry and the
`made` it says of a start or a run rest on it, where `made_by` is
an asker's word for one cell and nothing rests on it.

A start a node relays carries `asked`, who asked it as that node read
its asker at its own socket: `{"by": "person" | {"cell": ADDRESS},
"at": MILLISECONDS, "words": HASH}`. `by` is the person, or the cell
whose session claims the asking process, a claim that session writes
itself, so it tells which cell and proves none; `at` is when that node
counted the start; `words` is the SHA-256, in 64 lowercase hex digits,
of the bytes of its seed's `words`, one line feed, then its seed's
`link`, each as JSON decodes it and empty where the seed has none. The
seed is the value of the one word of its command that begins
`QUEST_WORKFLOW_SPROUT=`, and its `told`, which a node adds to, is
left out of the hash, as are the program its command runs and that
program's flags: the hash holds the seed's `words` and `link` alone.
It is never an asker's word: the node that
counts a start drops whatever `asked` a client or a worker's session
handed it and says its own. It says none where the start was relayed
to it, but for one it takes as an agent's, below, where an agent's
start has no cell, where its command has no
such word or more than one, where that word's value is no JSON object
whose `v` is 1 or 2 (the seed of a sprout that names its quest, hashed
as the first is and holding nothing of that quest), or where `words`
or `link` is said and isn't text; but for a cell's start that says
the person is behind it, below, whose `asked` says no `words`. The
node a start is relayed to keeps it on its line as `"asked"` only of a
start it takes as its maker's: relayed by the machine its `made-by`
names, over a link whose key proved that machine. It holds that for
itself, whoever works there: its sessions must run as an account of
their own, so none of them opens its socket, the asker that relayed it
must speak for a link, as no session or fenced process there does, and
the node's own record, laid as the machine was made, must name that
machine its maker; where one of the three fails of a start it took as
its maker's, its log says why once. Of every other relay
it drops it, keeping at most which session asked, below: one a worker
machine beside relayed, one over a link no key proved, a carry's
arrival where no person works, and any on a machine that keeps no
maker. An `asked` that isn't this shape, or says one of
its three keys twice, is read as none, as a `made_by` is, and a key it
doesn't know is passed over. One that says no `words` is read as
none too, unless it is a cell's that says `joined` once, as a count,
and `behind` as true, below. One left out says nothing: a node older
than `asked` relays a start without it and passes over it on one relayed
to it, so between a newer node and an older one a start begins as it did
and no session is told who asked. A session reads it by `StartedOwn`
(The Worker Socket).

Of the person's sprout whose surface that node proved (`"Sprout"`'s
`surface`, below), `asked` says `"surface": WORD` beside its three
keys: the one word the sprout said, 1 to 32 lowercase letters, such
as `"launcher"`. It is that node's own proof, never an asker's word,
and is worth what the proof is, a fence against habit and mistakes
and no boundary. No node says it of a cell's ask, of a plain start
or of a sprout whose word it dropped. A node keeps it only inside an
`asked` it otherwise keeps, of the person's ask and in that shape:
said of a cell's ask, in any other shape or twice, that key is left
out and the `asked` stands without it. The node that counts such a
sprout keeps on
its own line the `asked` it said, which it keeps of no other start
it counts for the person, so the session that start begins reads
there who asked and by which surface (`StartedOwn`, The Worker
Socket). A node from before the key passes over it inside an `asked`
it otherwise keeps, so a session there is told who asked and no
surface.

Where a cell's session asked a start and the node that counted it
proved which session that is, `asked` says `"asker": ID` beside its
other keys: that session's id, 1 to 64 lowercase letters, digits and
`-`. A node keeps it only inside an `asked` it otherwise keeps, of a
cell's ask and in that shape: said of the person's ask, in any other
shape or twice, that key is left out and the `asked` stands without
it. A node from before the key passes over it. A node says it of a
sprout it counts for a cell's session, and of no other start. At its
worker socket that is the one session it lists in the hold the
kernel names the asking process in, the session that sprout is
charged to. At its own socket it is the session the kernel and pi's
records prove asks, as they prove the session that ends a hold, and
it is said only where that session answers to the cell the start
counts toward; where they differ, or no session is proved, the key
is left out and the sprout begins all the same. No node says it of
a plain `"Start"` or of the person's sprout.

Where a worker machine's node relays a sprout to a worker machine
beside it, and gave that machine the quest the lane works to write
on its own word, as the sprout asked (The Worker Socket, a sprout's
`give`), `asked` says `"gives": ID` beside its other keys: that
quest's id. A node from before a quest took one session says it
too, of its asker's own quest, given unasked. It is the
node's word and no asker's: nothing asked at either of a node's
sockets sets it, and a node keeps none of one relayed to it. It is
held to an `asked` otherwise kept, of a cell's ask and as a quest's
id: said of the person's ask, in any other shape or twice, that key
is left out and the `asked` stands without it. The end of a link
that hears a worker machine beside it reads it before the start is
handed to its node (A Link), and nothing else does. A node from
before the key passes over it, and an end from before it hands the
start on as one that said none.

A node a start is relayed to keeps that key of a start it takes as an
agent's too, and nothing else the relaying node said. Where the link's
key proved the relay, the asker that relayed it is that link's own
end, and the start's `made_by` names a cell, its line says an `asked`
of its own: `by` that cell, `at` when this node counted the start,
`words` as it hashes the seed it was handed, or, of a sprout's own
command that hands none, the first words that command tells its lane,
hashed as a seed of those words and no link is, and `asker` as the
relaying node said it, in the letters above or left out. So a lane a
worker machine's session sprouts on a machine beside is known there by
the session that asked for it. The node goes by the relaying node's
word for which of its sessions asked and proves none of it, but
holds it to the sessions it lists: it keeps that `asked` only where
it lists a session on the relaying machine by that id, answering to
the cell the start's `made_by` names, as that machine's own link
has shown it; of a session it lists nowhere, under another cell or
on another machine it keeps no `asked`, says so once in its log,
and the start begins all the same. It keeps
nothing of how the asking hold stood; and where the start names no
cell, or its command hands its session neither one seed nor, as a
sprout's own, its first words, it says no `asked`. An `asked` so said
that names no session is kept on no line, as a node keeps none it
counts that says who asked alone. One so kept is told to the session
its start begins as the cell that asked and the machine that relayed
it, and nothing more (`StartedOwn`, The Worker Socket); a record is
drawn with no asker by it, and no node reads which session it names.

A `"Start"` a cell's session asks at a node's own socket may say
`"behind": true`: that session's word that the person is behind it,
as a sprout says it (`"Sprout"`). The node takes the word off the
start, and where it keeps it says an `asked` of that start though
its command hands its session no seed: `by` the cell, `at` when it
counted the start, and beside them `joined`, `unjoined_since` where
the asking hold's record says one, and `"behind": true`, read of the
one hold the asking process runs in as a sprout's are, below. Such
an `asked` says no `words`, and no other does: the key is left out,
never said empty and never a hash of nothing. The word is kept only
where the asking process is the very one that hold's one session's
presence names its owner: of its number, and begun at the tick that
presence says where the node reads when a process began, its number
alone where it reads none, as on a Mac. A session's harness asks a
plain start from pi's own process, and each command that session
runs is another, so the word is that session's only from this one.
A presence is its session's own word, so this bounds a command by
what it would first have to write over, and proves nothing more.
Where the node keeps none of it the start begins as one that said
nothing of who is behind it, with no `asked`, and the node's log
says why: of a command that session runs; of a hold that counts no
terminals, or isn't one session's alone; of a process the node can
place in no one hold, a conversation a pi host holds among them,
whose one process asks for each conversation it holds; and where
how the hold stood couldn't be read. Said on a start by any other
road, relayed or at a worker socket, nothing reads the word. A node
from before it passes over the word on a start, and one from before
`words` could be left out reads such an `asked` as none where the
start is relayed to it or its book's line is read: the start begins
or stands, no session is told who is behind its asker, and nothing
tells the asker so.

A sprout a session asks through its node's worker socket (The Worker
Socket) is said apart. Its command hands its lane no seed, but
where it names `quest_as`, and its
node says an `asked` of it all the same: `by` the cell
whose session asked, `at` when it counted the start, `words` the hash
a seed of what the lane is told first and no link would have (the
SHA-256 of those first words, byte for byte as the lane's command
hands them to its session, then one line feed, so a session hashes what
it was handed and parses nothing), or the hash of its seed where it
was handed one, `asker` the session that asked,
above, and, where it could read how the asking hold stood, among
those up to three keys more. A node from before this says one only
where it could read how that hold stood. `"joined":
COUNT` is how many terminals were joined to the hold the asking
session runs in as the sprout was asked, and `"unjoined_since":
TIME` since when none was, an RFC 3339 time, only where that hold's
record says one: both read from the record the hold's own holder
keeps of it where that holder counts, and of a hold held since
before holders did, counted from the marks its joins keep beside
that record, a file each join locks for as long as it lives. Such a
mark is any process's to make that may write that folder, so there
the count is worth what that folder's keeping is. A cell's sprout at
a node's own socket (`"Sprout"`), where every session of a machine
whose sessions run as its node's account asks, hands its lane a
seed, so its `asked` says `by`, `at` and `words` as any start's
does, `words` the hash of that seed; it says
these keys among them too, on the same terms, read of the one hold
the asking process runs in. There the asker runs as the account
that keeps that hold's folder, so a count made from marks is that
account's own to make, and is worth no more than its word. A cell
that is a conversation a pi host holds runs in no hold, and of its
sprout at a node's own socket that node says the two
by its own count of the joins of that conversation
said at that socket (`Joined`): `joined` how many stand, and
`unjoined_since` when the last left where none does, as that node's
clock read it; neither where it keeps no such leaving, none having
been told it since it began or 256 other conversations' last joins
having left since. Neither key means the node can't tell, never
that nobody is there. It says neither, too, while a view of that
conversation from another machine stands that none said whose
(`Joined`'s `afar`). A node keeps each join
of such a conversation told it in a file of its own beside
`carries.jsonl` (`joins-<realm>.json`), by the number of the
process that told it, written before the join is answered and again
as it leaves. A node started again in the same boot owes each join
kept there to its process, which tells it again only after its own
wait: until every join owed of a conversation was told again by its
process, or no presence of that machine says a host holds that
conversation any longer, which the node looks for as it reads a
hosted session's sprout, it says `joined` of that conversation only
while a join told to itself stands, and otherwise neither key,
never `joined` 0. A process that left while no node ran tells
nothing again, so its conversation reads so until it ends. A node
owes 256 joins at the most: where the file names more, views from
other machines among them, it owes none
and reads each conversation they name so until it ends. A node
that finds no such file, or one it can't read, as the first to keep
one does, reads every conversation a host there holds as it begins
the same way until each ends: a view begun under a build from
before joins said their own says nothing for as long as it runs,
and it can only be of one of those. That costs each machine once,
at its first start under such a build, any count of the
conversations standing then. What was kept in another boot says
nothing, no join outlasting its machine's start; a machine that
can't tell its boots apart reads it as kept in this one. Where the
file can't be written it is taken away, the node's log saying so
once until it is written again, from the first join or conversation
it would name, so the node after it reads every conversation
standing as it begins so; where it can't be taken away either, that
log says so and the node after reads it as it stood.
A machine switched back to a build from before joins were kept so
and forward again owes no join told in between, and counts no view
begun in between under a build from before joins said their own,
nothing recording that an older build ran; no switch goes back by
itself, so that is a hand's doing. A join the node refused is
counted by none, and the view that asked it may stand as long as
it likes and tells nothing more. So a join of
a conversation hosted on the node's own machine that it refuses
leaves that conversation read the same way, kept in the same file,
until no presence of that machine says a host holds it any longer;
one named before any presence said so is kept until one has and
then none does. A join refused because what asked was
told an agent's leaves nothing, an agent's view being nobody's, and
so does one whose words name no one conversation. Any other process
of that machine that reaches the node's socket can so stop a
conversation there reading as viewed by nobody, by one refused join
that names it. A node keeps 256 conversations so at the most, each
by a host's key and an id of 512 bytes at the most: a join refused
past either leaves every conversation hosted there read so until
the machine starts again, which the file keeps and the node's log
says once. That takes such a process 257 refused joins at the most,
naming conversations no host there has held, or one naming one in
more bytes; on a machine that can't tell its boots apart it stands until
the file is taken away. A view taken from another machine stands in
its host's count for as long as the command its link key ran there
holds its connection to that node. Where the far machine or the
road to it dies without a word, that is until the host's sshd gives
its peer up: 60 seconds where it is set as this repository's
`openssh` module sets it (`ClientAliveInterval 15`,
`ClientAliveCountMax 4`), and where neither is set, until the
kernel's own keepalive does, 7875 seconds by Linux's defaults (7200
idle, then 9 probes 75 apart). So `joined` may count a view that
long gone. A node from before a link key's join said its own
(`Joined`) counts no view taken from another machine, so its
`joined` 0 of such a conversation may be of one viewed from there,
and nothing in the line marks it.
`"typed": {"line": HASH, "at": MILLISECONDS,
"changes": [CHANGE, ...]}` is what the asking session said the
person typed to it, only where it said so: the SHA-256 of the typed
line in 64 lowercase hex digits, when it was typed, and one to eight
changes that line asks a look at, each text of 1 to 512 bytes.
`"behind": true` is the asking session's word that the person is
behind it, only where it said so. Who may say which, and what each
is worth:

| Key | Whose word | Worth | Who is refused it |
|---|---|---|---|
| `joined`, `unjoined_since`, and `asked_of`, which answers them to the lane (`StartedOwn`) | the node's own reading of the asking hold, or its own count of the joins said to it of a conversation a pi host holds | where that hold's terminals stood as its session asked, or how many joins of that conversation a process the node took for the person's own, the command a link key runs there among them, had said and not hung up, as far as the node that says so is believed | every session and every client: a worker's `"Sprout"` that says `joined`, `unjoined_since`, `asked_of` or `asked` is refused whole, as one saying any key that socket doesn't take, and of every other ask a node counts itself it drops whatever `asked` was handed, as above |
| `typed` | the asking session's, handed with its sprout by a process its pi started itself | nothing of a person: no node reads its line, time or changes, and none judges by them | nobody is refused a start for it, and it is dropped, the start begun all the same, where it isn't its shape, says a key of its own twice or, on the line that opens its connection, is itself said twice, and where the node that takes the sprout can't tell its asking process from a command the session fenced, or reads it at its own socket in a hold that isn't one session's alone, as below (`"Sprout"`); it is never said or answered without the node's `joined` beside it |
| `behind` | the asking session's, handed with its sprout by a process its pi started itself, or with a plain start by its pi's own process | nothing of a person: it is that session's word that the person is behind it, and no node judges by it | nobody is refused a start for it where it is `true` or `false`, and it is dropped, the start begun all the same, where the node that takes the sprout can't tell its asking process from a command the session fenced, or reads it at its own socket in a hold that isn't one session's alone, as below (`"Sprout"`); read back of a line or a relay that says it twice or as neither, it is unsaid and the rest stands; it is never said or answered without the node's `joined` beside it |

Each is left out, and the start begins as it would without them:
where the asking hold's record can't be read or counts no terminals,
as one whose holder is from before the count; where the start was
asked any other way than by a cell's sprout or by a `"Start"` its
session's own pi asks saying `behind`, above, every other `"Start"`
a client asks itself among them, and of the person's own sprout; where a
sprout at a node's own socket comes of a process the node can't
place in one hold there, but for one whose start counts toward a
conversation a pi host there holds of which a join stands at that
node, or the leaving of its last is kept there; where the
node the start is relayed to doesn't take it as its maker's, as
above, so on a worker machine one beside relayed it to; where either
node is from before these keys, an older one passing over them inside an
`asked` it otherwise keeps; and, in what a session is answered, of a
hold the node has marked (`StartedOwn`). A node from before `behind`
passes over it inside an `asked` it otherwise keeps.
They are read only of a
cell's ask, and an `unjoined_since` that is no time or is said twice
costs an `asked` all three keys, as a `joined` said twice or as no
count does. A worker machine keeps them on its line by the very rule it
keeps `asked` by, and a node that counts such a sprout, at either
socket, keeps on its line the `asked` it said where that says how the
hold stood or which session asked (`asker`, above), which it keeps
of no other start it counts itself but the person's sprout whose
surface it proved, above.

A start a node relays for a carry's arrival may carry `starter`, the
cell that node's book of starts names the starter of the hold the
session ran in there as the carry took it, which of a session a
carry brought there is the cell its arrival's line keeps, where it
keeps one (`left_started_by`, The Book of Starts): `{"cell":
ADDRESS}`. It is never an asker's word: the node that counts a start
drops whatever `starter` a client or a worker's session handed it
and says its own, or none. The node a start is relayed to keeps it
on its own line as
`"left_started_by"` only where the start is, word for word, the
arrival of a session a carry brings from the machine that relayed it,
a link's key proved that machine, and the asker that relayed it is
the end holding this node's claim on that machine, where its sessions
run as an account of their own: the proof by which it books a relay
as `relay_proven`. Of such an arrival relayed with no such proof it
keeps the word only where its own record says the same: the newest
carry it kept of that session, as far back as it looks at its
carries, a week, went from this machine to the one relaying, in the
arrival's quest, and names that cell the session's starter. So a
machine whose sessions run as its node's account, which proves no
asker a link's end, names the starter of a session it carried away
and takes back where the machine it went to says the cell it left
with, and names none the session gained while away. Of every other
relay it drops it. Anything but a
cell that could be an address is read as none,
as a `made_by` is, costing the start this word alone, and one left
out says nothing: a node older than `starter` relays an arrival
without it and passes over it on one relayed to it.

A start a node relays for a carry's arrival may say `"arrival_kept":
true`: that node kept the carry the start is the arrival of, from
its own machine to the one machine the start needs, as it reads a
`starter` off that carry's line. It is never an asker's word: the
node that counts a start drops whatever `arrival_kept` a client or a
worker's session handed it and says its own, and says it only where
it is so. The node a start is relayed to keeps the word on its own
line by the proof it keeps a `starter` by, and with no such proof
keeps none: the start is, word for word, the arrival of a session a
carry brings from the machine that relayed it, a link's key proved
that machine, and the asker that relayed it is the end holding this
node's claim on that machine. Whoever asks a start chooses its
command, so the shape of an arrival says nothing of the machine it
names; this word alone says that machine gave the session up, and by
it alone a node lets go of what that machine is still heard to say
of the session as its arrival presents (The Worker Socket). One
left out says nothing: an arrival a node older than `arrival_kept`
relays is held to that machine's word as it was. So between a node
that says it and one that doesn't, either way round, an arrival is
refused each name that machine's presence of the session answers to
for as long as that presence is heard to live, and holds them once
its session says them again after.

A start a node relays for a carry's arrival may say `"none_joined":
true`: no terminal ever joined the session it brings. It is never
an asker's word: the node that counts a start drops whatever
`none_joined` a client or a worker's session handed it and says its
own, and says it only where the start is, word for word, the
arrival of a session a carry takes from its own machine, it sends
the start on to another, and the hold that session is seen in on its
own machine says none ever joined it. That hold is read as it stands
when the arrival is asked: its record, where it still lives, as it
does while the session's own program closes or its holder runs what
the session named to follow it, and how it ended (`counted`) where
it is over; and either is read as the hold a session brought back
by its id alone ended in is read (`unjoined_since`, above), a live
one as of a hold over now. Of a session whose presence says a host
runs it, one seen out of its seat where sessions have seats, one
whose hold says no such count, or one a hold it kept as ended names
without saying the same, it says nothing. The node a start is
relayed to keeps the word by the proof it keeps a `starter` by: the
start is, word for word, the arrival of a session a carry brings
from the machine that relayed it, a link's key proved that machine,
and the asker that relayed it is the end holding this node's claim
on that machine, where its sessions run as an account of their own;
and it keeps it only where no hold it kept as ended itself names
that session without saying none ever joined it, so a session a
hold it keeps says lost a terminal on this machine is listed
whatever is said of it; a kept hold that won't read, or one past
the most a node reads of them, is not seen. So kept, it starts the
arrival's holder as one whose session never had a terminal joined
(`holder --never-joined`), and
the session's record says no `unjoined_since` until a terminal has
joined and left, a terminal being whatever joins its holder: the
window that follows a carried session from the machine it left
joins it so, and is counted and read as one. Of every other relay
it drops the word, so a
machine whose sessions run as its node's account keeps none. One
left out says nothing: a node older than `none_joined` relays an
arrival without it and passes over it on one relayed to it, and the
session it brings says `unjoined_since` from its arrival on, as
every carried session did before the word: listed, never hidden.
Each of the two says in its log what became of the word, so a
session listed where none was expected can be traced to the reading
that listed it. The node that counts the arrival of a session a carry
takes from its machine says whether the arrival says none ever joined
it, or which of its readings above left that unsaid, and that the
word is dropped where the arrival lands on that machine itself. The
node a start saying the word is relayed to says whether it kept it,
or which of these dropped it: no key's proof or no claim held, a
machine whose sessions run as its node's own account, a start that is
no arrival of a session from the machine relaying it, or a hold it
kept as ended. The machine and the session, being the asker's words,
are said quoted. A start that says nothing of its joins
has no such line.

A start may say `"unattended": true`: nobody attends the session it
starts, so that session is to put nothing to the person. It is asked
of the node that keeps the session, not of the machine it starts on:
that node keeps the word on its book's line (`unattended`, above),
and the session reads it there as it reads who started its hold
(`StartedOwn`, The Worker Socket), by nothing it was handed as it
started. A start that leaves it out says nothing, and it is left
out wherever it is not true, so a start somebody attends reads the
same to a node of any build. The word is true or false and nothing
else: a start that says it in another shape is no start at all,
refused as `a start's unattended is true or false and this one says
a string: ...`, by what it says and ending on what a start says
there instead, since a start read without the word would begin a
session somebody attends. The word only ever makes a start
stricter, so a node keeps it of any asker and of any relay, proved
or not, and never drops it as it drops a `starter` or a
`none_joined` it can't prove. A node says the word itself, whatever
the ask said or left out, of each start it counts, relayed by no
other node, whose asker runs in a hold its book keeps so: a sprout
at either socket, a fork of a session in such a hold, and a start
such a session asks; a start relayed to it keeps what its relay
said, which the node that counted it judged. Its log says each
start it so marked. It says nothing of a start whose command is
exactly a gate's or a lend's (`nix-offload answer` or `nix-offload
lend`, a quest's id and forty lowercase hex digits) where its asker left
the word out: one begins no session and asks nobody, and the machine
that answers it may be from before the word, whose end would be
asked no start that says it.

No road by which a node itself starts a session anew or moves one
drops the word. A reopening somebody asks is no such road: it says
the word only where its asker says it or runs in a hold kept so, so
a session nobody attended that ended, reopened from a hold somebody
attends, is attended from then.
As a node keeps a carry of a session from its machine it keeps the
word on the carry's line (`"unattended": true`), as its book says it
of the hold that session runs in then, read as that line's `starter`
is, or, where the carry's proof of that hold failed and so keeps no
starter, of the hold the session's presence names (A Held Session);
it is never a caller's word: one handed in makes no session
unattended and takes the word from none. It keeps the word so whoever
asked the carry, the person among them: a move changes the machine a
session runs on, never who answers it. The arrival that carry asks
says it off that line, and so does the start by which the node
brings the session back where the carry failed with nothing
started. The line a node keeps of a hold for what comes back after a
boot keeps it too (A Held Session), and the start that begins the
session again says it. A start or a reopening that says the word
crosses a link only to an end whose hello says `unattended`: any
other is asked nothing and its asker is refused, as `<machine>'s
mycelium is too old to keep a start as one nobody attends: ...`, in
words that say what mends it, a build of mycelium there that keeps
the word, and where such a start is kept so meanwhile, the machine
whose link refused by its name, and that end on who is told. So a
carry of such a session to a machine whose end is older fails as its
arrival is relayed, and the session is brought back where it left,
kept so still. A node from before the word reads a line that holds
it, a start's, its book's or one kept of a hold, as it reads any
word it doesn't know, and writes the line again without it: a
machine taken back to such a build keeps the word of no session, and
a session that reads `StartedOwn` there is told nothing of it.

A start may say `"rehearsal": true`: the session it starts is a
rehearsal, a run of the true road that is no real work, whose asks
no list, bell or count of the person's shows (a session's
`rehearsal`, above). The word rides every road `unattended` rides,
beside it, and neither stands in for the other: a start may say
either or both. It is asked of the node that keeps the session,
which keeps it on its book's line (`rehearsal`, above), and the
session reads it as it reads who started its hold (`StartedOwn`,
The Worker Socket), by nothing it was handed as it started. It is
left out wherever it is not true, and is true or false and nothing
else: a start that says it in another shape is no start at all,
refused as `a start's rehearsal is true or false and this one says
a string: say true where its session is a rehearsal, or leave the
word out`. The word hides what its session asks, so a node keeps it
only of a start that makes its own hypha: one whose command is a
sprout's own (`"Sprout"`, below) and hands its session a seed that
names no `quest`, no `quest_as` and no `link`, whichever asker or
relay says it, proved or not. Two starts more are kept, each of a
session the book keeps so: the arrival of a carry, where the line
this node kept of that carry says the word or a relay a link's key
proved passes it on, and the start by which a node itself brings a
session back, after a boot or a carry that failed. Every other
start that bears the word is refused and begins nothing, and none
is begun without the word in its place: `a start is kept as a
rehearsal only where it makes its own hypha, and this one <what it
is>, so nothing was started: ...`, ending on what starts as one,
where what it is reads `is no sprout's own command`, `names the
hypha its session works`, `names an id for its hypha`, `is seeded
with a link, which a hypha that stands may hold`, `hands its
session no seed, so nothing says which hypha it makes`, `is the
arrival of a carry whose line here says no such thing` or `is the
arrival of a carry relayed by an end no key proved`; the book keeps
the refusal as it keeps any. A node says the word itself of each
start it counts, relayed by no other node, whose asker runs in a
hold its book keeps as a rehearsal's: a sprout at either socket, a
fork of a session in such a hold, and a start such a session asks,
but for a gate's or a lend's as above; its log says each start it
so marked. So what a rehearsal's hold asks is held to the same
rule: a sprout that makes its own hypha begins as a rehearsal, and
a fork, which joins its source's hypha, a sprout onto a hypha and
any other start such a session asks are refused. A node says in
its log each hold it begins as a rehearsal, one line a hold, as
`rehearsal starts: the hold <id> begins here as a rehearsal, asked
by the cell <address>`, or `by the person`, or `by nobody its start
names`, so what reads a machine's log counts them; the id is the
one the session's row says it is held by. As a node keeps a carry
of a session it
keeps the word on the carry's line as its book says it of the
session's hold, never as a caller says it; the arrival that carry
asks says it off that line, as does the start that brings the
session back where the carry failed, the line kept of a hold for
what comes back after a boot, and the start that begins the session
again. A start or a reopening that says the word crosses a link
only to an end whose hello says `rehearsal` (A Link): any other is
asked nothing and its asker is refused, as `<machine>'s mycelium is
too old to keep a start as a rehearsal: ...`, in words that say
what that end would do with it, what mends it, where a rehearsal is
started meanwhile, the machine whose link refused by its name, and
that end on who is told. A start that says both words is judged by
`unattended` first. KNOWN: no need places a rehearsal by which
machines keep the word, as `keeps_unattended` places a start
nobody attends, so one placed on a machine whose end is older is
refused by the link once that machine is chosen. KNOWN: a node
from before the word reads a start said at its own socket without
it and begins real work, so a command says the word by a sprout
alone (`mycelium sprout --rehearsal`), which such a node refuses.
A session a program hosts and one started by no node are never
rehearsals. KNOWN: a node reads which hypha a session works only
of its presence, once it runs, so a session started as a rehearsal
that takes up a hypha that stands by its own tool is its harness's
to refuse, and no node's.

A node placing a start that says the word passes over each machine
whose record doesn't say `keeps_unattended`, so the start goes to a
machine that keeps the word where one would take it, in place of the
link's refusal once a machine is chosen. It does so by a need of its
own, `"keeps_unattended"`, which it adds to the work it places and
which no asker says: a placement's record shows it, and the work asked
of the machine chosen never names it. A machine so passed over reads
`tern hasn't said its node keeps a start as one nobody attends` among
the reasons, never that it doesn't keep the word, since a record not
heard since its node began says nothing either. Where only that word
kept the start from a machine, its refusal goes on after whatever else
it says: `Only the word that nobody attends it kept this start from
tern and skiff: neither has said its node keeps that word, and a node
that doesn't would read the start without it and start a session that
asks as an attended one does, so none was asked. What mends it is a
node there that says it keeps the word, as a build of mycelium at
kestrel's or later does, which is for whoever keeps that machine to
bring about. No call starts it there until then: a session that meets
this tells its orchestrator, as a finding`. It names the machine
placing where that says `kestrel`, says `tern hasn't said` of one such
machine and `none of tern, skiff and wren has said` of three or more,
and a refusal that ends on who is told already is left as it is. An
offer to make a machine is read as meeting the need: what a machine
not yet made runs is unknown, and the link to one made refuses the
start where its node proves too old, so a machine may be made and then
refuse. A carry's arrival that says the word is placed by the need as
any start is. `mycelium carry`'s own choice of a machine weighs no
such need, and the arrivals it asks whether a machine would take say
no word yet, so that ask weighs none either: the link's refusal stays
their net.

A session's record says `asked_by`, who the node that counted its
start found asking it, in the shape a `made_by` is said: `"person"` or
`{"cell": ADDRESS}`. Each node says it from its own book, of the newest
line for the session's hold, as it says `made_by`: of a start it
counted at its own socket, the person where the line is booked as the
person's, or the cell an agent's start is booked as counting toward,
the same reading it relays as a start's `asked`; of a start relayed to
it, the `by` of the `asked` its line keeps, so only what its maker's
node said, which that node says only of a start whose command hands
its session one seed. A line's `by` is not in every case what the node
judged of the asking process: the person's fork of a fenced session is
booked as an agent's of that fence, which no session claims, so it
says none. It says none of an agent's start
no session claimed, of a relayed start
whose line keeps no `asked`, of a start whose line says it brought a
session back (`resumes`, `reopens`) or was a carry's arrival
(`arrives`, `carried`, `left_started_by`), since whoever asks to
bring back or move a cell makes none, and where its book has let the
line go. So the word is of a hold's booked start and does not outlive
that hold: a session brought back or carried says none from then on.
A session takes the word of whichever hold its presence says it runs
in or that joined it, as it takes a `made_by`, and a hold two living
sessions claim names none. The book writes no line for a program a
hold's own process named for it to start next (`AgainOwn`, The Worker
Socket), so a session that began so still says who asked the hold's
first start. The line's marks are the node's reading of the command's
words as it was asked, and they err both ways. A session brought back
by other words than pi, named bare or by a path the node knows as the
person's, with `--session` and its id alone, or one the node didn't
hold as ended, is booked as new work and names who asked that; but
the start by which a node itself brings back a session whose carry
failed names nobody where its line names the starter that session
left with (`left_started_by`) or says it left with none
(`left_with_no_starter`), whatever its words. A
start worded in an arrival's shape is marked `arrives` whatever else
its words begin, so new work so worded names nobody: an asker's words
can take its name away and put no other in. A line an older node
wrote, or wrote again, keeps no `arrives` and says an arrival only
where it started uncounted or names the starter its session left
with, so another such arrival names the person, or the cell that
ordered the carry. So the machine
a start was asked on says who it found asking wherever the session
landed, and a third machine says none. It is a node's reading and no
proof: a claim proves no cell, among the sessions of one pi host the
cell is the one the asking process names in its own environment, and
the person is what a node takes its asker for where nothing says
otherwise. Where it says `"person"` of a start the node counted
itself, it is the book's word that `StartedOwn` answers as
`"unknown"` (The Worker Socket): a session that reads it of itself is
told no more by it and takes no leave from it. It is another word
than the `asked_by` a run says. It is said beside `made_by`, the
asker's own word, and
never in its place, so a reader tells the two apart, draws each and
weighs neither: the two agreeing proves nothing more. A record's
`asked_by` that a reader can't read is read as none, as its `made_by`
is, and a node older than it says none.

A start may carry `zone`, where within the checkout it was asked in its
work lies, as `home/someone/harbour`: a sprout a `prefers_in` rule
moves out of a zone below its checkout's top carries it, beside the
words telling its session that zone, and so does one asked in a zone
by its place that isn't checked out where it was judged. A start
relayed carries it whole.
A machine declaring `trees` begins a start carrying one in a tree cut
for it, within the launcher that runs it, where the zone is a path of
plain parts, each of ASCII letters, digits, `-`, `_` and `.` and none
opening with `-`, spelled as its parts are: no `.` or `..` part, no
doubled `/` and none ending it; any other, or a start no launcher runs,
starts as before. In `zone`'s place a start may carry a repository, as
`example.com:owner/skiff`: a host, a colon, and an owner and a name
of plain parts, the host whole, so `github.com` and never `github`,
opening with a letter or a digit, and every letter small, as the
node that asks it spells it from its asker's word (The Worker
Socket). A machine whose `trees` give `repository` begins it in a
tree that program cuts of its own checkout of that repository; one
spelled any other way is no repository and no zone, and starts as
before. It holds a colon, which no zone does, so neither is read as
the other. The node placing a start carrying such a zone would rather a
machine declaring `trees`, after every preference the start names and
below its tier, so it still goes where none declares one; among offers
to make, only at no greater price, offers costing nothing being one
price whatever currency each names, below any that costs. Prices are
compared within one currency: between two offers that cost in different
currencies the currency's code decides, as no rate is known, so a
machine cutting trees may be made, or passed over, at either's price. A
start preferring `"trees"` itself has it weighed where it names it,
above the price, as any preference.
The node weighs what a machine declares,
so one running the start with no launcher still begins it where it
would have. The start asked of the machine chosen doesn't carry that
preference, and `"Place"` and `"PlaceToStart"`, which carry no zone,
never weigh it, so they may answer otherwise than the start goes. A
sprout carrying a zone waits three minutes longer for its session to be
present, since a cold cut takes that long. A node older than `zone`
passes over it, and begins the start where it would have.
A zone that is the word `none` alone, in any case, is no zone: the
machine the start lands on cuts no tree for it and begins it as one
that carries none, which for a start held strict that names no
folder is a folder of its own, by an id that machine makes, as a
sprout asked for no repository begins, while a start not held strict
that names no folder begins at its sessions' home, as it did; and
the node placing it would rather no machine over another for cutting
trees, as it would for a start that names a zone. A zone whose path
only ends in the word is a zone still, and one so named at its
checkout's top can't be asked for.
A worker's session that sprouts on a machine beside its own with
that word is asked of that machine as a sprout for no repository is:
its start names a folder of its own, by an id the asking node makes,
and no zone, so a node from before this word cuts no tree for it
either, and its first words end as those of a sprout with no
repository do.
A worker's session that sprouts with no repository, naming no
machine, on a cloud machine being emptied, one that says `cordoned`
as `never`, is asked so of a cloud machine beside its own instead:
one a sprout there may name, the one placement would choose now,
looked for once, and its node's log says the machine it went to and
that its own is being emptied. One that names a folder of its
asker's tree, which is on that machine alone, or that machine by
name, is refused in a line that names no flag past the mark and ends
on what its asker can do; so is one from a hold that may sprout
nothing looser than strict, which no machine beside begins, and one
no such machine takes now. A sprout that tolerates `cordoned` begins
where it was asked, as does one on a worker that costs nothing, both
judged as placement judges any start.

Each minute a node tells the cells that started and own a lane that
sat idle. A session counts as such a lane where it is held, idle,
waiting on nothing its person must answer (no `wants`), and idle for
35 minutes or more since its last turn ended, by its presence's
`usage.turns.last.at`, else its `since`, else its `at`: the 30 at
which a harness parks a session at rest, and five more for that park
to be made and heard. The finding is said only of a lane that holds
a process. A parked session holds none: its presence says `parked`,
it reads as `ended`, and nothing is said of it, so the cells of a
lane that parks at the half hour are told nothing, and those of one
no harness parks are told five minutes later than the half hour the
finding names. A session
waiting on work of its own is no such lane: one holding a heavy lease
whose subject opens with the word `background` and whose `until`
hasn't passed, or one
whose presence lists what it `waits` on. Leases are read on
the node's own machine only. A harness is to say every job a
session has out as that presence's `waits`. The note it keeps of
them, in
`job-workflow/running/<session>.json`, is the session's own
record, and a node reads none, whoever wrote it and wherever it
lies: a session whose harness notes a job and says no wait counts
as waiting on nothing.
A lane's cells are
its `started_by` and its `owner`, each where it reads as an address.
The node tells only a cell running as a session on its own machine,
so a start relayed and booked on two machines is told once, and an
owner named on a third machine is not told. It tells each cell in one
finding from `mycelium@<machine>`, listing at most 20 lanes, each by
its address, machine, held id and idle minutes, and counting the
rest, with how to end one: `mycelium holds <held> end`, told to the
cell its `started_by` names, for a lane on
the node's own machine or one on another machine that its book names
a starter of and one session claims, as it judges an end asked of it;
that machine ends a start for its starter only where its own book took
it as relayed from there. Any other lane's line says it ends only
itself, and
the cell is told to ask it to run `mycelium holds self end`; so does
every lane's line in what its `owner` is told, where that is another
cell than its starter, since a node ends a hold by its id for the
session that runs in it and for its starter, and for no other; and so
does a lane's line in what its starter is told where no session on the
node's machine has that cell as the first address its presence lists,
since an end is judged by that address alone. A finding whose every
lane ends only itself names `mycelium holds self end` alone. A lane on
another machine whose presence names, as its hold, an id a holder
could have that a record or a socket among the node's own held
sessions bears, or names such an id while that folder can't be looked
into, is such a lane whatever the node's book
says, and its line says in place of the id that it is held `under an
id this node can't tell from a hold of its own, so it isn't repeated`:
the node reads an id as a hold of its own first, so an end asked by
that id would end a hold that lives there under it, and whatever
else of a hold lies there, or a folder unread, is counted all the
same. A lane is told
once per idle stretch, keyed by when its last turn ended: it is told
again only once it has run a turn and gone idle afresh, or a day after
it was told while it stays idle. The node keeps what it told in
`idle-told-<realm>.jsonl` beside `starts.jsonl`, its realm's own since
two realms' nodes keep their state in one folder, a line for each
stretch and cell told, `{"cell", "session", "since", "told"}`, written
whole and put in its place as each notice is sent, so a node started
again, as each take of one starts it, tells no cell twice. It is read
only where it is a plain file of eight mebibytes at most, never
through a link; a line that doesn't read is passed over, and a stretch
told a day or more from the node's clock, before it or after, is let
go. Where that file can't be read so as the node starts, holds lines
none of which reads, or can't be written as a notice is sent, the log
says so, naming it, and the cells are told once more. Where its own
file isn't there yet, the node reads in its place, the same way, the
`idle-told.jsonl` an earlier node kept for every realm, and takes what
it holds as told; it never writes that file, and reads it at each
start until its own is there, which the first notice sent makes it,
and no more after. Anything at its own file's name, a link or a folder
too, leaves the earlier file unread. Two realms' nodes each wrote the
earlier file whole, so it holds what the last of them told, and the
other's cells are told once more. Taking both files away has a node
tell every cell afresh.
A notice that can't be sent is tried again the next minute.

In the same minute a node tells the same cells, the same way, of each
lane that ended with no end asked: a lane's `started_by` and `owner` as
the node's own book of starts names them for the machine and held id
it started it under, each told only where it runs on the node's own
machine, in one finding listing at most 20 lanes. Only the lanes a
finding lists are kept as told; where more are due its last line says
`and <n> more, told at this node's next look`, and they are. A lane
held on the node's own machine is judged
by what its holder kept as `<id>.ended`
(A Held Session): it is told where that says neither `asked` nor a
`code` of 0, and says a `code` or a `signal`, so an end somebody asked
for, a program that exited 0 and a hold that never started its program
are told to nobody. Its line says how it ended, `exited <code>` or
`was killed by signal <signal>`, never its `tail`. Its session is the
one the node last saw running in that hold as its own, by the process
or wake file its presence names, or, where it saw none so, the one it
last saw say it is joined there, as a hosted session says; of two
seen as its own, the one listed last; else the one of its
machine whose presence names the outcome's `pid` as its `owner.pid`;
where neither names one the line says `its session isn't known here`,
and such an end from before the node began is not told at all, since
a machine started again ends every hold so and its sessions come back
under other holds. One whose session runs again, is carried from here
or waits its turn is not told. A lane held on another machine is
judged by less, as a link says only that a session ended: it is told,
as `ended, and how is kept on <machine>, not said to this node`, with
when its presence was last written, once the node has known it gone
for ten minutes, where its presence didn't say `parked` (a link takes
`parked` from the last presence it tells of a park of its machine's
own that names no `wake`, saying `ended` there at the time the hold it
parked in ended, once the end its node kept of that hold says the
hold's program ran as its `owner.pid`, began by its `at` and ended no
earlier, so nothing is left to start it), carries no
`unreachableSince` (a session given up after its link dropped, which
nothing said ended), its id is present on no machine, no later
presence of its id went from another machine (a lane carried on is
judged where it went last), no node here saw its id stand on another
machine after it went, this node's own among them (a lane that moved
on is no loss where it left, though it ends where it went), and no
node here relayed an end of its hold in the last two days. Its id
stands on another machine after it went only by that machine's own
presence of it whose `at` is later than the `at` it went with. One
written before shows where it was, so a lane seen elsewhere only so
is held back while it stands there and judged once it doesn't. A
stub, which says `relayedFrom`, is no machine's own word, and a
link keeps it with no time, so it is present as no session and
holds nothing back: its lane is told as one that stands nowhere is,
though the stub names a third machine it lives on. One kept with a
time, as a store from before links took it away may hold, holds
back as an older word does. A presence under the node's own machine
is that machine's own word whatever `relayedFrom` it says, to that
node alone: a node that hears that machine as a worker drops such
a word, and any other keeps it as a stub. So to every other node
that lane stands nowhere, and one that knew it where it left tells
its going from there as a lane lost, with the words to bring it
back there, while it runs where it landed. A presence under the
node's own machine that names that machine itself is no such word:
no session of a machine's own names one, the node lists it with
an empty `presence` (A Link), and standing or gone it is no
machine's word of where a lane went. Nor is it a session back.
But while it stands the node's store takes no other machine's
word of its id, so nothing here says where the lane stands: its
going is told only where the node of the machine it went from,
asked how its session stands (below), answers `ended`, and to
nobody otherwise: no link lets such a file
go but its own machine's word of a session the file says was
relayed from it. The two times are
two machines' clocks, so a move on quicker than they differ is not
seen as one, and a lane that ends where it landed so is told as
lost where it left; and a word from before the going, under a clock
that runs ahead by more than the time since, reads as written
after it. A node sets such a word aside where its own looks say
better. Of each machine's latest going of a session it keeps the
`at` that going said and the look at which it first knew it. Its
looks are counted, never timed by its own clock, which may be set
anywhere; a going is known anew only where its machine says
another `at`, and is kept though a look's list lacks it, since a
list that read short lacks what still went, until 11,520 looks
have lacked it, eight days of them at a look a minute; and a look
that tells nothing, the carries unread, takes the goings in all
the same. When it first knew a session gone, by which a loss is
settled and told within the day, is kept and forgotten the same
way and known anew the same way, so a list that read short has no
loss told again, and a lane back and lost again between two looks
is told of both. A presence of the id under
another machine whose `at` is no later than a going from that
machine the node knew at an earlier look than it knew the lane's
own going is from before
that going, whatever its `at` reads: it is no move on and no later
going. A store keeps one presence of a session, so the going of
the machine a lane was carried from is known before the lane
stands where it landed, and a lane carried from a machine whose
clock runs ahead and lost where it landed is told. A node that
first knows both goings at one look, as one just started does, or
first hears the older word after the going, has the two times
alone. Seen standing, that word is then kept as a move on for
eight days; gone, it reads as a later going for as long as it is
kept, a week from when it was let go here. A going is told only
within a day of the node knowing it, so that loss is told only
where the older word's week ends inside that day. Each `at` and
id is its machine's to say, so a machine of the realm can keep a
loss untold on purpose by a fresh word of the id, and neither the
order of a node's looks nor a bound on how far two clocks differ
would close that. The ends
a node relays, by a person's or a starter's ask or a cell's end of
the lane it sprouted beside, are kept in `lost-asked-<realm>.jsonl`
beside `starts.jsonl`, a line each of `machine`, `held` and `at`,
the machine and hold asked by whatever name that machine answered
as, after a first line whose `first` says when a node here first
kept the file. An answer that names another hold is noted of
neither hold, since it says nothing of the one asked, and the log
says both, so either is told if it ends with no end asked. An end
that went to the link and was answered by nothing is noted as one
answered is, since it may still end the hold there. A note holds
for two days from when it was made, by this machine's clock as a
going is judged, and is let go sooner at the tenth of ten looks of
this node, one after another, that each see a session running in
its hold, where each of the nine after the first came two minutes
or less after the look before it, and not before it by this
machine's clock, and the tenth comes ten minutes or more after the
note: an end takes a hold within seconds, so that one took
nothing, which the log says, and the hold's loss after is told as
any is. A node that runs looks once a minute. A look that comes
more than two minutes after the one before, or before it, is the
first of a new ten for each hold it sees, and where that throws a
count away the log says so: how long after the one before it
came, to the second, or only that it came before it, and how many
notes' counts it threw away. So one look at
a presence not yet taken away, by a node that slept that long or
whose clock was stepped, lets none go, as the first look of a
node started again lets none go. A look that does not see the
hold running, since its machine is out of reach or its session
parked, starts its count again too, on purpose: the loss of a hold
behind a link that drops within each ten minutes, or on a node
with one late look in each ten, may stay untold for the note's two
days.
A going seen to be a move on is kept there too, for eight days, a
line of `machine`, `session`, `said` (the `at` of the presence that
went) and `at`, so a later going from that machine is judged afresh;
one that stood elsewhere at no look this node made is never seen
so, nor one a node from before these lines wrote the file after,
which keeps none of them. The
file is written whole and read where it is a plain file of eight
mebibytes at most. Nothing that
ended before `first` is told, a lane here by its outcome's `at` and
one elsewhere by the count below, so a node that first runs this
tells of no lane already ended but one elsewhere whose machine
dated its going at `first` or after; a file that can't be read is said
in the log and counts as first kept then. So a lane elsewhere that
quit of its own accord, or was ended by an ask this node didn't
relay, is told too, as ended and how not known. The node counts a
session gone from when it first read it so, or, of one gone before
the node's first look, from when its presence was last written, and
afresh once its id has been present again, and
tells of none gone a day or more by that count, and of one whose
count begins ahead of its clock only once ten minutes of it have
run, and so never where that is past the week the store keeps
one gone; a lane here is told
only within a day of its outcome's `at`. A lane's machine, held id
and title are the book's; a `"` in a title is said as `'`, since the
title is said in quotes. Its address and its session's id are its
presence's word, another machine's for a lane elsewhere: an address
that isn't letters and digits alone, 32 at most, is left out, the
line saying `a lane`, and an id that isn't letters, digits, `-`, `_`
and `.` alone, 128 at most and opening with a letter or a digit, is
not repeated, the line saying so. Each end is told a cell once, kept
in `lost-told-<realm>.jsonl` beside `starts.jsonl` as what was told
of idle lanes is kept, read and written the same way, its `session`
holding `<machine>/<held>` and its `since` when the lane ended, or
for a lane elsewhere when its presence was last written. Two things
the node reads hold a finding back while they stand: a living hold
on its own machine whose command names the session, as its carry's
arrival or as pi's resume of it, which may run with no presence
written yet; and a carry of the session that its own machine's node
told this one of, from that machine, not refused, and ordered within
the hour before the look, which that node lands or brings back. Past
either, the lane is told as any is. A worker machine tells the machine
that made it of no carry, so a carry its own node makes holds
nothing back there. The finding says no words that start a session.
It ends with what to read first: how the session stands on the
machine it was held on and on any it was carried to, `mycelium
stands SESSION` asked there, where only `ended` is a loss and any
other word is a session that may run yet. It grants nothing: who
may start a session again is judged as any start of it is.

Before it tells of a lane held elsewhere the node reads that first
itself: it asks the node of the lane's machine how its session
stands there, over the link that reaches it (`Stands`, A Link),
one ask a machine a look naming each such session, 256 at most an
ask. It asks only of a lane that a cell running here is yet to be
told of, and only where a link reaches that machine or rests from
it, which the ask dials again; a lane on a machine no link reaches
is asked nothing of and told at that look, as it was before there
was an ask. A lane is asked of once while this node runs and the
lane is due, and once more only where the answer was `unknown`,
never a third time whatever came of either ask. It is held back
while an ask of it is out, thirty seconds at the most, and from an
`unknown` until the ask put once more, at the first look ten
minutes or more on. What the other node answers decides what is
told:

- `runs`, `parked` or `carried`: told to nobody, for as long as
  this node runs. The log says once `MACHINE's node says the
  session ID runs there, so its lane, held HELD, is told as ended
  to nobody`, or `is parked there`, or `was carried on to OTHER`.
- `ended` whose `how` is `asked`, or `exited` with `code` 0: told
  to nobody, as a lane held here that ended so is. The log says
  once, in the place of `runs there` in the line above, `was ended
  there as asked, by WHO`, the asker left out where that node says
  none, or `ended there as its program exited 0`.
- any other `ended`, one that says `exited` and no `code` among
  them: told as a loss that machine confirms, the line saying
  `it ended, as MACHINE's node confirms: its session is` `` `ended`
  `` `there since TIME`, the time left out where what that node
  said reads as none.
- `unknown`, the first time: told to nobody yet. A node answers
  so of an end it saw less than ten minutes ago, and a node sees
  an end later than the lane's presence goes. So the lane is asked
  of once more at the first look ten minutes or more past the one
  that read the answer, where a cell is yet to be told of it and a
  link reaches its machine or rests, and is told as that answer
  says, whatever it is. The log says once `MACHINE's node couldn't
  say how the session ID stands there, as a node can't of an end
  it saw less than ten minutes ago, so its lane, held HELD, is
  asked of once more ten minutes on and told as that answer says`.
  A lane that a presence naming this machine shuts out is not
  asked so, and is told as ended to nobody.
- `unknown` a second time, or where the lane can't be asked of
  once more: told as before, the line saying after `not said to
  this node` that `its node, asked how its session stands, couldn't
  say (` `` `unknown` `` `)`. A worker machine's node answers `unknown`
  of every end while its park markers can't be read and of one
  from before its record began, so a hush on it would tell such a
  loss to nobody.
- no answer in time, a link that took the ask and dropped before
  it answered, a refusal, an answer of another kind, or an answer
  that names no word for the session: told as before, saying `its
  node, asked how its session stands, gave no answer`.
- a link from before the ask, at either end, or an ask that
  couldn't be put: told as before, saying `its node couldn't be
  asked how its session stands`.

Wherever the ask comes back with a reason, the look that reads
what came back says one line in the log of the lanes that ask
named: of a refusal, of no answer in time, of a link that took the
ask and dropped before it answered, of an answer of another kind,
of a link from before the ask and of an ask that couldn't be put,
and not of an answer that names no word for a session. It says
`MACHINE's node said nothing of how the sessions of N lanes stand
there, so each is told as before it was asked, saying so: WHY`,
though a node a link from before the ask reaches, or one the ask
couldn't be put to, was handed nothing to answer. N counts the
lanes the ask named that are lost lanes yet at that look, and S
those of them that look finds told on `ended` alone (below), which
are then told to nobody. Where S is more than none and fewer than
N it says before the colon `, but the S of them a presence that
names this machine shuts out, told to nobody`. Where all N are, it
says in place of `so each is told as before it was asked, saying
so` the words `and a presence that names this machine shuts each
of them out, so none is told to anybody`, and nothing more before
the colon. Where none of the lanes the ask named is a lost lane at
that look (each came back, aged past telling or is known gone
anew), N is how many the ask named and it says in place of those
words `and at this look none of them is a lost lane to tell of`.
WHY
is made one line. Of a refusal it is what the asked machine said,
or what this machine's own end of the link said where it refused
the ask itself and put nothing to that machine, and a refusal may
say anything, this node's own reasons among them: the line doesn't
tell whose word it is. Of every other way it is what this node, or
its link, says came back. A lane asked once more (below) whose ask
couldn't be put is not among the lanes the line is said of: it
waits, which a line of its own says, and where every lane the ask
named is such a lane this line is not said.

One lane is told on `ended` alone: one whose session's id a
presence under the node's own machine that names that machine
goes by. That presence keeps any other machine's word of the id
out of the node's store, so the lane may run where it landed and
read here as back nowhere. Where no link reaches its machine at a
look, nor rests to be dialled, it is left out of that look and of
each after, until a look at which one does or until it is due no
longer. Asked, any answer but `ended`, or none, tells it to nobody
for as long as that presence stands and this node runs, and so
does an ask that couldn't be put once it was out (its link dropped
or didn't come, or is from before the ask) and a session's name
its machine would refuse the whole ask for. Answered `runs`,
`parked` or `carried`, the log says of it what it says of any
lane so answered, above. Of every other the log says once
`MACHINE's node didn't say the session ID ended there, and a
presence that names this machine keeps any other machine's word
of it out, so its lane, held HELD, is told as ended to nobody`.
Not so a lane the node told a cell of before that presence came to
stand, on anything but `ended`: while the presence stands it is
left out of each look and asked nothing more, and what was
answered of it before is let go with no line in the log. Once the
presence goes it is asked of once more, at the first look ten
minutes or more past the look that found the presence gone at
which a cell is yet to be told of it and a link reaches its
machine or rests, and that cell is told on that answer as any lane
is told. The ten minutes are the settle any going has: another
machine's word of the id can land only once the presence is gone,
and where one lands within them the lane is back and its machine
is asked nothing. The log says nothing of the settle, and a
presence that comes to stand again within it has it begin anew
when that one goes, so one that comes and goes more often than
every ten minutes keeps the lane unasked and untold for as long as
it does. Until it is so asked it is told to no cell more, and the
first look past the settle that finds it can't be asked says once
in the log `MACHINE's node is yet to be asked once more how the
session ID stands there, so its lane, held HELD, is told to nobody
more until it is: WHY`. WHY is `no link reaches MACHINE`; or, of a
session whose name its machine would refuse the whole ask for,
which is asked of nobody for as long as it is due, `an ask names
no id as long as its session's, so none is put`; or `this look
runs where no ask can be made`. Where the ask is put and couldn't
be, over a link from before the ask or one that went first, no
cell is told on that either: the lane waits to be asked over
another link to its machine, never over the same again and never
by dialling a machine at rest, and the look after each such ask
says the line once more, with `, over a link that comes after its
ask couldn't be put` before the colon and what came back as WHY.
It is so asked once for each time such a presence goes and stays
gone the settle where an ask was answered, and nothing but the
presence and the settle pace that; one that waits keeps its wait
through a presence that comes and goes again, and nothing but a
link's coming and that settle pace its ask. Where one comes to
stand while an ask of the lane is out, the first as one after, its
answer is read under it: `ended` tells it, `runs`, `parked` or
`carried` has the log say of it what it says of any lane so
answered, and any other, or none, is let go as the one before was,
the log's line of an ask that came back with a reason counting the
lane among those shut out; but an ask once more that couldn't be
put leaves the lane waiting for another link, as above, under the
line said of that.
The look that finds such a presence gone knows anew, from then,
the going of a lane no cell was told of, where a look of this
node since it started saw the presence stand: but for the word
of a machine the presence says it was relayed from, another
machine's word of the id can land only once it is gone, so the
going settles again, is asked of again whatever was answered
before, and is told as any lane is, within a day of that look.
Not so a lane the node told a
cell of, at a look that saw the presence stand or at one before
it stood: it keeps the clock it had, so the presence's going
begins no second day in which to tell it. Both are the node's
memory alone. A node
started again after the presence went reads the going as its
first look reads any; one started again while it stands, or
after a telling and before the presence came to stand, knows
the going anew when it goes, a lane told before it started
among them, which may then be told once more.

Only a lane its machine's node says `ended` is worded or counted
as a loss confirmed. The log's line of a finding sent, `told CELL
of N lanes ended with no end asked`, goes on where any of the N was
asked of: `, C of them confirmed ended by their machines' nodes and
U whose nodes didn't say how they stand`. What was answered is kept
in memory alone, so a node started again asks once more of each
lane still due. Two things it leaves: a session its machine says
runs that dies there later with no presence written is told to
nobody by this node, and a lane said `carried` is not asked after
on the machine it went to.

`"Sprout"` starts a session of new work, as `mycelium sprout` asks, held
in no window: the node makes the `"Start"` and starts it as above, under
the same limits. `words` is the work, a link alone or words, which
become the session's first words; `from` the cell it comes from, by
its address or its hypha's id: one to forty letters, digits and
dashes, opening with no dash, so it is never a flag in a command
that names it; `on` the machine; `needs`,
a list of needs as a `"Start"`'s work says them, such as `"cloud"`,
a machine that costs money (`mycelium sprout --need cloud`), which
it must meet; `model`, the model its session runs on
(`mycelium sprout --model`); and all but `words` may be left out. A
model is a provider's and its own name,
such as `"anthropic/claude-fable-5-2"`: letters, digits, `-`, `_`,
`.`, `/` and `:`, opening with none of `-`, `/` and `.` and holding
no `..`, so it is never a flag, a path from the root or one that
climbs, and any other word in its place is an error saying it names
no model. Pi is told it as the last
two words of the sprout's command, `--model` and the name, and that
command is a sprout's own still; where a sprout names none, the
machine it starts on chooses. A node from before `model` refuses a
sprout naming one, as any field it doesn't know, and a machine whose
node is from before reads the command as no sprout's own, so a worker
machine there keeps no agent fence for it. A worker's sprout names one
too ([The Worker Socket](the-socket/the-worker-socket.md#the-worker-socket)). `typed` is what the
person typed to the session that asks, as a worker's sprout says it
and on its terms (The Worker Socket): its shape, that no start is
refused for it, and that the node keeps it only of a process its
session's pi started by itself and fenced in nothing. `behind` is
that session's word that the person is behind it, `true` where it
says so, as a worker's sprout says it and on its terms (The Worker
Socket): kept of the processes `typed` is kept of, and dropped with
the same lines of the log. The node reads
the one hold the asking process runs in by the kernel's word, as a
worker socket does of its own, and says how that hold stood, and
what was typed, in the `asked` of the start it makes (`"Start"`),
which says them only of a cell's sprout: of the person's own, and of
an agent's that counts toward no cell, it keeps none, and of that
keeping none alone it says nothing. It says them only where that
hold is one session's alone, too: where the presences standing on
its machine name a process that is the hold's program or runs below
it, and never the node's own, as the owner of one session and no
more, and that process is on the asker's line. A pi that session
started runs in its hold, and so does every session of a pi that
hosts several, and a session whose pi runs beside the asker's below
one program, and a hold's terminals tell of none of those: of a
hold with more such sessions, wherever in it they are owned, or
with none while a session is owned higher on the asker's line, or
with one that is owned off that line, the node keeps neither word.
What its reading of the asking
hold drops it says in its log whoever asks, the person's sprout
too, once the sprout is judged one it may start and before it is
known to have begun, and the sprout starts all the same:
`the asker in HOLD, at the node's own socket,`
and then the words a worker socket's node says after `ADDRESS in
HOLD` of a hold that counts no terminals, or of a process it can't
tell is its pi's own; of a hold that isn't one session's alone,
`the asker in HOLD, at the node's own socket, asked a sprout from a
hold that isn't one session's alone: N sessions here are owned, as
their presences say, by a process in that hold, M of them on the
asker's line, so whose terminals its count tells of can't be said,
and nothing is kept of how that hold stood`, ending `, nor of what
it said was typed` where it said that, `N` being how many, 0 among
them, and `M` how many of those are owned on the asker's line; and,
where the node took no process for its
asker, or that process runs in no one hold here or can't be told
from one that took its number, `a sprout at the node's own socket
said what was typed, and none of it is kept: WHY; it goes on as one
that said nothing typed`. Of a process it places in no one hold
whose start
counts toward a conversation a pi host on that machine holds, the
node says in a hold's place how the joins of that conversation
stood as it counted them (`Joined`), and keeps what was typed on a
hold's terms, naming it in what it drops `the asker of the hosted
session SESSION, at the node's own socket,`; where no join of that
conversation stands and it keeps no leaving of its last, none
having told it of one since it began or 256 others' last joins
having left since, it says of it what it says
of any process in no hold, since a join from before joins said
their own can't be told from none. Which of a host's conversations
asks is the one the asker names its own, as the cell its start
counts toward is, which proves nothing. How an asker stood is read
before its start is counted, on a reading of the sessions standing
there of its own, so the node keeps it only of a start that counts
toward the cell it was read for: of any other, an agent's that then
counts toward no cell among them, it keeps neither word and says `a
sprout at the node's own socket was read as asked by WHOM where the
node read how its asker stood, and its start counts toward WHOM:
the sessions standing here changed between the two readings, so
nothing is kept of how its asker stood`, ending `, nor of what it
said was typed` where it said that, `, nor of its word that the
person is behind it` where it said that, and `, nor of what it said
was typed or of its word that the person is behind it` where it said
both, each `WHOM` being `the cell ADDRESS` or `no cell`. A line that
says `typed` twice is read
as one that says it not at all, at this socket and where it opens
a connection at a worker's, every other key held to what it is
held to, one said twice among them: no sprout is refused for it,
though a node from before this refuses such a line whole, as this
one does still of a sprout asked on a worker's connection that
already holds a presence. Of that,
and of a `typed` said once in no shape the node reads, though not
of one said as `null`, the node says in its log as it reads the
line, where the line then reads as a sprout's, whatever becomes of
that sprout, `a sprout at SOCKET said what
was typed, and none of it is kept: WHY; it goes on as one that said
nothing typed`, `SOCKET` being `the node's own socket` or `a worker
socket`, and `WHY` `its line said it twice, and two readers would
keep either` or `what its line said is no shape this node reads`.
A node from before `typed` refuses a
sprout that says it, as any field it doesn't know, and begins
nothing; `mycelium sprout --typed` then asks once more without it,
at once and on no other refusal, saying on its error stream what it
says of a worker's node from before it, and `mycelium sprout
--behind` does so of a node from before `behind`.
Words after `--typed` that
are no JSON, or are JSON none a harness says, the command leaves out
before anything is asked, saying `mycelium sprout: --typed is left
out, since WHY: the lane is asked all the same and is told nothing
of what was typed`. `quest` is the quest its session works, by that
quest's id (`mycelium sprout --quest`), as a worker's sprout names
one and on its terms (The Worker Socket). One that names a quest a
session this node holds extends is refused as it is there, in the
same words and before who asks is read, whoever asks: home holds
every session of its realm whole, so it sees one that extends the
quest on any machine a link reaches. The log says `a sprout is
refused at the node's socket: the hypha it names is one a session
extends`. The start the node asks itself for a desk that has no
cell is not held to this: what staffs a desk is its feeder's to
judge. A plain `"Start"` here whose command opens a new pi told the
quest to load, `QUEST_WORKFLOW_AUTOLOAD_ID=ID` among the variables
a harness's held spawn sets, is as much that quest's second
session, and is refused in the same words before anything starts,
with no line in the log. One the person asks is refused nothing
and starts: the refusal's way is a sprout, which a session takes
and a hand at a launcher can't. A start that reopens a
session, as a
regrow's, a carry's arrival and one the node brings back are, opens
no new pi and is refused nothing by this; nor is a sprout or a
start asked under a name (`once`) by which the node holds a start,
as there, so an ask again is answered the session its first ask
began. KNOWN WRONG: a start
relayed here from another machine is not held to this by the node
it lands on, and `mycelium fork` begins a second session on its
source's quest. `give`, by which a worker's sprout asks that the
machine its lane lands on be given the quest (The Worker Socket),
is refused here, where no machine is given a quest on a sprout:
`<here> gives no hypha on a sprout at its own socket, so nothing
was started: ask again without `give`, and its session is told the
hypha all the same`, which the log says whole after `a sprout is
refused at the node's socket: `. It is a yes or a no, written only
where it is a yes, and any other shape is no sprout. A node from
before `give` refuses a sprout that says it, as any field it
doesn't know, and begins nothing; `mycelium sprout --give`, which
goes only beside `--quest`, then asks nothing more, since the same
ask without the word starts a session where its quest isn't held,
and ends ``the node here is older than --give, so nothing was
started: `mycelium sprout -- WORDS`, with no --quest and no --give,
starts a lane that makes a hypha of its own``, at a worker socket
as at the node's own. The session is told `Work them in
hypha ID: extend it now, with hypha extend ID, and make none. If that
is refused, say so to FROM in the refusal's own words and do
nothing more.` in place of the words that have it make a quest,
and after it only how it speaks to the person; `FROM` is the
cell the sprout says it came from, and where it names none the
session is told `say so in this session, in the refusal's own words,
and do nothing more`. Of a link the work is `that link`. Both
sockets say the sentence by one function, so it is written once. Its
seed is then of a shape of its own (below). The node first asked
writes that command, and nothing of the quest goes beside it: a
`"Start"` has no such key, so a node it is handed on to, and a link
it crosses, need no word of it. A word that is no quest's id is
refused `not_a_cell`, in the worker socket's words for it, which say
no more of the word than its first 80 letters. A node from before
`quest` refuses a sprout that says it, as any field it doesn't know,
and begins nothing; `mycelium sprout --quest` then asks nothing
more, since the same ask without the quest starts a session that
makes a quest of its own where one was named, and ends ``the node
here is older than --quest, so nothing was started: `mycelium sprout
-- WORDS`, with no --quest, starts a lane that makes a hypha of its
own``, at a worker socket as at the
node's own; with `-o json` it prints that as `{"Err": WORDS}`, as a
socket answers a failure. A node from before `typed` too names that
key first at its own socket: the command asks once more without
`typed`, as above, and the refusal for `quest` is its answer. The
command holds the word to a quest's id itself, before either socket
is asked, saying `--quest takes` where a socket says `the key quest
takes`. `unattended` is `true` where nobody attends the session it
starts (`mycelium sprout --unattended`) and is left out otherwise:
the start the node makes of the sprout says the word (a start's
`unattended`, above), so the node that keeps the session keeps it,
and a sprout asked from a hold kept so is kept so whatever it says.
It is true or false and nothing else, refused in a start's words
for it. A node from before `unattended` refuses a sprout that says
it, as any field it doesn't know, and begins nothing; `mycelium
sprout --unattended` then asks nothing more, since the same ask
without the word starts a lane somebody attends, and no call starts
such a lane there, so it ends `the node here is older than
--unattended, so nothing was started: it would start the lane as
one somebody attends. What mends it is a build of mycelium here
that keeps the word, this command's build or a later, which is for
whoever keeps this machine to bring about. No call starts such a
lane on this machine until then: a session that meets this tells
its orchestrator, as a finding`, at a worker socket as at the
node's own; with `-o json` it prints that as `{"Err": WORDS}`. A
node from before `"Sprout"` is asked no `"Start"` in the sprout's
stead where the word was said, since it would read that start
without it, and the command says the same of it. `rehearsal` is
`true` where the session it starts is a rehearsal (`mycelium sprout
--rehearsal`) and is left out otherwise: the start the node makes
of the sprout says the word (a start's `rehearsal`, above), and a
sprout asked from a hold kept as a rehearsal's is kept so whatever
it says. A rehearsal makes its own hypha: a sprout that bears the
word, by its own saying or by its asker's hold, and names a
`quest`, with `give` or without, or a `quest_as`, or is seeded with
a link, or whose seed is left out, is refused in that start's
words and begins nothing. It is true or false and nothing else,
refused in a start's words for it. A node from before `rehearsal`
refuses a sprout that
says it and begins nothing; the command asks nothing more after
that, since the same ask without the word starts a session whose asks
reach the person, and ends `the node here is older than
--rehearsal, so nothing was started: it would start the lane as a
session whose asks reach the person. What mends it is a build of
mycelium here that keeps the word, this command's build or a later,
which is for whoever keeps this machine to bring about. No call
starts a rehearsal on this machine until then: a session that meets
this tells its orchestrator, as a finding`, at a worker socket as
at the node's own, and of a node from before `"Sprout"`, which is
asked no `"Start"` for it; with `-o json` it prints that as
`{"Err": WORDS}`. A sprout that says both words to a node from
before both is told of the one that node's refusal names. Any
other refusal
of such a sprout is said as the node said it. `tolerates` is the
taints of the machine it starts on that its work doesn't mind, each
by its key, as a start's work says them (`mycelium sprout --tolerate
KEY`, given again for each), and is left out where it says none. A
sprout names 32 of them at most, each in 64 characters at most. One
past either is refused before any start is asked and before a line
of the log says a key of it, the count judged first, in words that
end on the call that names a key: by the command before it asks a
socket, ending 64, since a node from before the bound judges
nothing; by the node's own socket; and by a worker socket. Of one
refused at either socket the node's log says a line, naming no key.
A start another node hands on is not judged so. The
start the node makes of the sprout tolerates each, so a machine that
takes only work tolerating a key, which refuses the sprout that
names it ending `ask again with --tolerate KEY`, takes the one that
says the key; a key lifts nothing that no toleration lifts. A node
from before `tolerates` refuses a sprout that says one, as any field
it doesn't know, naming the field, and begins nothing; `mycelium
sprout --tolerate` then asks nothing more, since the same ask
without its keys is weighed as work that tolerates nothing, and no
call sprouts such a lane there, so it ends `the node here is older
than a sprout's --tolerate, so nothing was started: without the word
it would weigh each machine as for work that tolerates nothing. What
mends it is a build of mycelium here that reads the word, this
command's build or a later, which is for whoever keeps this machine
to bring about. Until then no call asked of the node here sprouts a
lane that tolerates a taint: a session that meets this tells its
orchestrator, as a finding`, at a worker socket as at the node's
own; with `-o json` it prints that as `{"Err": WORDS}`. A node from
before `"Sprout"` is asked the `"Start"` the command judged, as it
is of any sprout, and that start's work tolerates the same keys,
which every node reads. `once` is its asker's own name for the
start, 1 to 64 bytes, as a `"Start"` carries one and for as long,
and as a worker's sprout names one (The Worker Socket): asked again
under it by the same asker, the session that began, landing or
landed, is answered, by its hold and by the address a session of it
is present as, and no second is begun. The ask again is judged as
any sprout is before its name is read, so one the judging refuses
is refused; past that the name alone is compared, with who the node
judged asked and the cell the start counts toward, so an ask again
that says other words, another folder or another machine is
answered the first's start all the same, and nothing in the answer
tells an earlier start from one just begun. A name is held in the
node's memory for 3,600,000 ms from its start, the hour a start
counts, 4,096 at the most, the oldest ended let go first. A sprout
refused before it started, or whose start failed, lets its name go,
so asking again tries afresh, but for one sent to another machine
that answered nothing, which is asked there again under the same
name for that hour, as a start's is. One that started and of which
no session was present in time keeps its name for that hour, so its
refusal ends `; its name stays held to that start for the hour it
counts, so asking again under it begins nothing more, and a sprout
under another name begins anew`. Asked again under it, the node
answers the start it ended: it waits as long again for a session of
it and refuses as before, but where the first said `so it was
ended` it says ``so ending it failed: nothing is held as HELD;
`mycelium holds` lists what is``. A node started again holds no
name, and refuses one its book says landed within the hour as it
does a start's, `it started already under that name, before this
node last started: MACHINE holds it as HELD`. A name of no bytes or
past 64 is refused `a start's name is 1 to 64 bytes, and this one is
N` and nothing is begun. A node from before `once` at this socket
refuses a sprout that says it, as any field it doesn't know, and
begins nothing; `mycelium sprout --once` sends this socket the
name, and where a node from before it refuses the ask, the command
asks once more under none and says so, and asking again there begins
a second.
`surface` is which of the person's surfaces asks, as its asker says
it: one word of 1 to 32 lowercase letters, such as `"launcher"`. The
node keeps the word, but for two told below, only of an asker it
proves to be the program its machine declares as proving its
surfaces (`proves_surfaces`, above).
That asker is the person's by every mark the node reads of who asks;
the kernel's control group of the process at its connection ends,
below the person's service manager, in the unit declared, whole; the
kernel names as that process's program the file the declared path
leads to, read at each proof; and the process is still the one that
connected. On a Mac, whose kernel keeps no control groups, the unit
declared is a label of launchd's: the process runs the declared
program, its own memory holds that label, launchd itself started it,
launchd itself names it as the process it runs as that label in the
account's login, and the kernel's own number for the process is the
same before those four are read and after. Launchd is asked by
`launchctl print` of the label in that login's domain. What the
command writes holds the login's environment, so the node reads two
of its lines, the one that says launchd runs the job and the one that
names the job's process, and keeps, logs and sends nothing else of
it. A Mac's kernel names a file that has two names by either, so
the declared program is also taken by the name a store keeps of it
in the `.links` folder of a folder the program lies under, where
that name is the same file, and by no other second name. That
program answers for each
surface that asks through it, and the node proves it alone. The log
says one line of each
sprout that says a surface, once who asks is judged, whether the
sprout then starts or is refused: `a sprout is asked by the surface
launcher: its asker runs in the unit background.slice/agents.service
as the program this machine declares as proving its surfaces`, or `a
sprout says the surface launcher asks it, and the word is dropped:
WHY; it goes on as one that named no surface`. WHY is the first of
these that holds: `its asker is an agent's process`; `what this
machine declares gave no answer as it was read`; `this machine
declares nothing as proving its surfaces`; `this machine's kernel
names no unit of a process`; `nothing names the process that
asks it`; `the unit its asker runs in couldn't be read: ERROR`; `its
asker runs in the unit
FOUND, not in DECLARED, which this machine declares as proving its
surfaces`, or `its asker runs in no unit of the person's service
manager, not in DECLARED, which this machine declares as proving its
surfaces`; `DECLARED, the program this machine declares as proving
its surfaces, leads nowhere: ERROR`; `the program its asker runs
couldn't be read: ERROR`; `its asker runs the program FOUND, not
LED, where DECLARED leads, which this machine declares as proving
its surfaces`; `the process that asked can't be told from one that
took its number since`. On a Mac the four that name a unit give
way to these, in the order the node reads them: `this
machine's kernel tells nothing of its asker, as it tells nothing of
a process that has ended`, first and once more as the last; `the
program its asker runs couldn't be read: this machine's kernel
tells nothing of it`; after the program is the one declared, `its
asker holds launchd's label FOUND, not DECLARED, which this machine
declares as proving its surfaces`, or `its asker holds no label of
launchd's, not DECLARED, which this machine declares as proving its
surfaces`; `this machine's kernel tells nothing of launchd, which
would have started its asker`; `its asker holds launchd's label
DECLARED, which this machine declares as proving its surfaces, but
launchd didn't start it itself`; `launchd names no process that it
runs as DECLARED, which this machine declares as proving its
surfaces`, where that command can't be run, ends badly, as it does
of a label launchd knows no job of, or names no one process of a
job launchd says it runs; `its
asker holds launchd's label DECLARED, which this machine declares
as proving its surfaces, but launchd runs another process as that
label`. FOUND and LED are written with
each line break and each letter that draws nothing as its escape,
such as
`\n`: a process names the unit it runs in and the path of its
program, and one said as it is would begin a line of its own in the
log. What is said for a surface in any other
shape is never said back: `a sprout names the surface that asks it
in no word of lowercase letters, 32 at most, and the word is
dropped; it goes on as one that named no surface`. A dropped word
refuses nothing: the sprout is judged and started as one that named
none. After a switch that moves the declared link, the program still
running is the old one, and its word is dropped until it is started
again. One word is proved by less: `"command"`, which means the
`mycelium sprout` command asked as the person and by no session,
typed or run by a unit of theirs. Whatever program of the person's
says it at this socket is a command of theirs, so the node keeps it
of any asker that is the person's by every mark it reads of who asks
and is still the process that connected, whatever program it runs
and whatever its machine declares, on a Mac as elsewhere; it reads
no program for it, and of its unit one thing. On Linux the word is
dropped of a process in a service a command had the person's
service manager start, told as the asker of a `"Steer"` that speaks
as the person is (below): a session starts such a service for a run
that must outlive it, so a session asks what runs there. The log's
line of
it is `a sprout is asked by the surface command: its asker is a
process of the person's own, which is all the word says of it`, and
a word dropped is said as any is, WHY then one of `its asker is an
agent's process`, which a session that runs the command is,
`nothing names the process that asks it`, `the process that asked
can't be told from one that took its number since` and `its asker
runs in UNIT, a unit a command started`, UNIT the service's name,
its first forty letters. The word is so
proved of a sprout alone: a steer, a bid or an arrangement that says
it is proved as any surface's word. `mycelium sprout` says it where
it asks this socket and says no cell asks (`asker`, above); a node
from before `surface` refuses that sprout whole, naming the field,
so the command asks once more without it, at once, saying on its
error stream `mycelium sprout: the node here is from before a
sprout said which surface asks it, so it is asked once more without
it: its start is kept as one no surface asked`.
A second word is proved of another program: `"portal"`, which a
portal says where the person asks from one in a terminal the person
opened. A portal runs in no unit and under no label. So where the
word isn't proved as any surface's is, the node keeps it of an
asker it proves the portal as `"Keyed"` proves it (The Person's
Marks): a process of the person's own login, running the program
its machine declares as `proves_keys`, read where it leads at each
proof, and the very process that connected. The log's line of it is
`a sprout is asked by the surface portal: its asker is a process of
the person's own that runs the program this machine declares as
saying where the person's keys go`. Where its asker is neither, the
word is dropped saying both: WHY as above and, after it, `, and its
asker isn't proved the portal: NOT`, NOT the first of these that
holds: `this machine declares nothing as saying where the person's
keys go`; `nothing names the process that asks it`; `it isn't read
as a process of the person's own login`; `this machine's kernel
names no program of a process`; `the program this machine declares
as saying where the person's keys go leads nowhere`; `process PID
isn't read as running the program this machine declares as saying
where the person's keys go`; `the process that asked can't be told
from one that took its number since`. Where NOT is WHY's own words
it is said once, and an agent's asker is said WHY alone. It is
proved so of a sprout and a steer, and of that word alone: another
surface said by the same program is dropped as any process's is. A
bid or an arrangement that says `portal` is read as one that says
any surface is, of the program declared as `proves_surfaces` alone,
and refused of the portal as of any asker no unit proves (Biddings,
Arrangements): each lets something go out in the person's name. The
proof vouches for less than a surface's own does. A line the portal
says the person typed to a cell is held as theirs, as its `Keyed`
of that cell is (The Person's Marks); a sprout that says
`typed_here` is not kept as typed by it.
The node says a proved word in the `asked` of the start that
sprout makes and keeps it on that start's line (a start's `asked`,
above), where the session it begins reads it (`StartedOwn`, The
Worker Socket); it keeps the word nowhere else, and of a sprout
that makes no start the log's line is all it leaves. As all of who
asks, the proof is
a fence against habit and mistakes, not a boundary: a process of the
account that no fence holds can set itself in that unit and run that
program. A sprout refused before who asks is read says no line of
its surface, and a worker's sprout (The Worker Socket) names none. A
node from before `surface` refuses a sprout that says it, as any
field it doesn't know, naming the field, and begins nothing, so an
asker that says it asks again without it.
`typed_here` is whether the person typed its words where it was
asked, as a surface that takes their words says of its own prompt:
`true`, and left out where it says nothing. The node keeps it with
the mark it lays of the start, which that start's session asks of
(`WasStarted`, The Person's Marks), and nothing else comes of it.
The person's sprout of words alone says it. One that names its
`asker` too is refused as one said beside `typed` is; one whose
`words` are a link alone is refused `` `typed_here` says the person
typed a sprout's words where it was asked, and this sprout is of a
link alone, which is no words of theirs, so nothing was started:
leave `typed_here` out ``; one an agent asks is refused
`` `typed_here` says the person typed a sprout's words where it was
asked, which only the person's own login says, and an agent asks
this one, so nothing was started: leave `typed_here` out ``; and one
whose asker the node can't see as the person's own login, asking
from a session signed in to at the machine's own screen and keys or
as the program proved to ask for the surface it names (The Person's
Marks), is refused
`` `typed_here` says the person typed a sprout's words where it was
asked, which only the person's own login says, and the node can't
see that login ask this one, so nothing was started: leave
`typed_here` out ``, which says no more of what asks, so that it
stays one line whatever asks. Nothing is begun for any of them.
`mycelium sprout --typed-here` says it, and refuses it itself from a
worker's session. A node from before `typed_here` refuses a sprout
that says it, as any field it doesn't know, naming the field, so the
command asks once more without it, at once, saying on its error stream
`mycelium sprout: the node here is from before a sprout said its
words were typed where it was asked, so it is asked once more
without it: its session isn't told the person typed them`.
`asker` is the cell that asks it, by its address, where its asker
says a cell asks and not the person, as a need no cell holds does
for the cell it starts: its session is then told what a worker
socket's lane is (The Worker Socket), `The cell ADDRESS sprouted
this session from its words`, to be weighed as a peer's ask, and
its seed names that cell as the one it came from where it names no
`from`. This socket proves no asker, so the word is its asker's
alone: the node keeps nothing of it, trusts nothing by it and
counts the start as it does any other, and the word only lowers
what the words may ask. It is 1 to 32 letters and digits and is
never said back; one that isn't, one said beside `typed`,
`typed_here` or `behind`, and one whose `words` are a link alone are
each refused by the code `not_a_cell` in one line that ends on a way,
and nothing is begun. `mycelium sprout --asker ADDRESS` says it, and
refuses it itself from a worker's session. A node from before
`asker` refuses a sprout that says it, as any field it doesn't
know, naming the field, and begins nothing; its asker asks no
start in its stead, since the same sprout without it tells its
session the person asked.
An agent's process is not the person, so the session of its sprout
is never told the person sprouted it where the sprout says nothing
of them. An agent's sprout of words that names no `asker`, says
none of `behind`, `typed`, `typed_here` and `persons_model`, and
asks for a session pi draws is asked as a cell's, the node laying
its `asker` itself. That is the cell of the session it proves asks,
as it proves one that ends a hold, or else the cell its `from`
names, where that is a cell's address. Its session is then told
that cell sprouted it, as above. With neither it is refused
``an agent's sprout that says nothing of the person is told as a
cell's ask, and this node proves no cell's session asks this one,
so nothing was started: say the cell that asks with
`--asker ADDRESS` ``, and nothing is begun. An agent's sprout of a
link alone and one that asks for no screen of pi's stand as asked,
since a cell's ask is of words and for a session pi draws; so does
the sprout the node asks itself for a desk, whose session is told
its feeding first.
`screen` is the screen its session has: `"none"` where pi is to
draw nothing of it, since what asks draws it itself, and left out
where pi draws it as it draws any. A sprout that says it has its
command set `PI_SCREEN=none` just before `pi`, after its seed's
variable where it has one, and the command is a sprout's own still:
word for word as a sprout's is, that word once, there, with that
value. A session so started has no screen of pi's for as long as it
runs: what starts sessions on its machine attaches none to it, so
it is seen, and what it asks is answered, only by what draws it.
The word is `"none"` and nothing else: a sprout that says another
is no sprout at all, refused as `` `screen` takes the one value
"none", for a session with no screen of pi's, and this is WHAT: say
"none", or leave it out for a session pi draws ``, WHAT being
`another string`, `a boolean`, `a number`, `null`, `a list` or `an
object`, and nothing is begun. The person's sprout alone says it:
one that names its `asker` too is refused by the code `not_a_cell`,
``a sprout that says a cell asks it starts a session pi draws, and
this one asks for no screen of pi's, so nothing was started: leave
`screen` out, or leave the asker out where the person asks``, and a
worker's sprout (The Worker Socket) refuses the key as one it
doesn't know. `mycelium sprout --screen none` says it, and refuses
it itself from a worker's session. A node from before `screen`
refuses a sprout that says it, as any field it doesn't know, naming
the field, and begins nothing. The command asks that node nothing
in its stead and ends `Ask again without --screen for such a
session, or with it once this machine's mycelium is this command's
build or a later`: an asker that can show a session pi draws asks
once more without the word and says that it did, and one that
can't starts nothing. A command that sets
`PI_REALM_CHOSEN_BY=sprout` last before `pi`, after `PI_SCREEN=none`
where it has that, is a sprout's own still, once, there, with that
value, by which its session's presence says a sprout chose its
realm. A node has a sprout's command say it where three things
hold: the sprout is asked at its own socket by a session it proved,
or at a worker socket by the session of the hold it is asked below
(The Worker Socket); it begins on that node's machine; and that
session's own presence there says under `realmChosenBy` a starter's
word in shape: a small letter, then small letters, digits and
dashes, 32 in all at most. So a lane takes the realm of the session
that sprouts it and says so, and one it sprouts in turn says it
too. A lane below a worker's hold that would run a bare `pi` runs a
sprout's own command in its place, handed no seed, since only that
command says the word. No other command says it: not a sprout that
begins on another machine, and not one whose asker says no word, or
one out of shape. A session
begun again as its machine starts is told the word no second time.
`quest_as` is the id its session's quest is made under, where its
asker names one: an id the asker minted for a quest no session has
made, so it can say the new cell's address, the id's last part,
before a session of it is up. It is written as a quest's id is, one
to 40 letters, digits and dashes with no dash first, and goes into
the seed the session is given, as `quest_as` there (below), and
nowhere else: the session is told first what one naming no id is,
and a `"Start"` has no such key. That is all the node does with it.
It keeps no id, knows no quest and judges nothing of whose the id
is, so the minting is the asker's: an id a quest already has, or
whose last part a cell already answers to, is the asker's fault,
and the session's harness is held to find it: it makes no quest
under such an id, has its session work under no quest that stands,
and says so in the session.
Named beside `quest` it is refused `not_a_cell`, ``MACHINE takes
`quest` or `quest_as` on a sprout, never both, so nothing was
started: leave one out``; written otherwise it is refused
`not_a_cell` too, ``MACHINE makes no hypha under "ID", so nothing
was started: `quest_as` is one to 40 letters, digits and dashes, no
dash first. Name one so written, or leave it out and the session
mints its own``, `MACHINE` the node's own and `"ID"` the first
letters of what was said, a backtick among them as its code point,
in no more than 24 characters, its quotes among them, so the
refusal is under 240 where its machine is named in 34. Where the
seed is left out, for words past what one
holds or for what the session was told after, the id goes with it,
the session makes its quest under an id of its own, and the node's
log says so by the sprout's id. A node from before `quest_as`
refuses a sprout that says it, as any field it doesn't know, naming
the field, and begins nothing: its asker asks once more without the
key and learns the id once the session is up. A worker's session's
sprout names the id on these terms too (The Worker Socket), its
lane handed a seed as a sprout naming its `asker` is. `mycelium
sprout --quest-as ID` says it to either socket; refuses it beside
`--quest` before a socket is asked, `--quest names a hypha already
made and --quest-as the id one is made under, and a sprout takes
one of them, so nothing was started: leave one out`; and of such a
node, at either socket, asks once more without the key, saying on
its error stream `mycelium sprout: the node here is from before a
sprout said the id its hypha is made under, so it is asked once
more without it: its session makes that hypha under an id of its
own`.
`persons_model` is which models the person named to the asking
session, where a cell's session says them: a list of one to eight
`{"model": NAME, "at": MILLISECONDS}`, `NAME` a model's name, one to
64 small letters, digits, dots, dashes and underscores, a letter or
digit first, and `at` when the person typed it, a whole number none
below zero. A list of any other shape, or an entry with a key beside
the two, is no request, and its reason opens ``not a request:
`persons_model` on a sprout takes a list of one to eight {"model": a
model's name in small letters, "at": when the person typed it, in
milliseconds}, so nothing was started: say it so, or leave it out``:
a list read in part would hand a session fewer models than the
person named with nothing said. The node keeps them only where it
keeps `typed` (above, in the table of whose word each key is): of a
cell's sprout it counts, handed by a process the asking session's pi
started itself, and of no other, its log saying which words went.
Those kept go into the seed the session is given, as `persons_model`
there (below), as they were said, and nowhere else: a `"Start"` has
no such key, and the hash a start says of its seed, of its words and
link, stands as it was. That is all the node does with them. It
names no model for the session and judges nothing by one: what a
session does with a model the person named to another is its
harness's. Only a seed whose `v` is 1 holds them, so where the
sprout names the `quest` its session works, or its seed is left
out, the node's log says `a sprout at the node's own socket said
which models the person named, and its command hands its session no
seed that holds them, so its session is told of none`, and the
start goes on. Beside `asker` it is refused `not_a_cell`, ``a
sprout that says a cell asks it says nothing of the person, and
this one says which models they named, so nothing was started:
leave `persons_model` out, or leave the asker out where the person
asks``. A known wrong: where a node can tell of no process that its
session's pi started it, as on a Mac, it keeps none of them, as it
keeps nothing typed there. A node from before the key refuses a
sprout that says it, as any field it doesn't know, naming the field,
and begins nothing. A worker's session's sprout says them on these
terms too (The Worker Socket). `mycelium sprout --persons-model
JSON` says them to either socket; refuses a list of any other shape
before a socket is asked, in the words above after `not a request:`;
and of such a node, at either socket, asks once more without the
key, saying on its error stream `mycelium sprout: the node here is
from before a sprout said which models the person named, so it is
asked once more without it: its session is told of none`.
`kind` is the kind of work the sprout hands over, where its asker
says one: one word of 1 to 32 lowercase letters, digits and dashes,
a letter first, such as `build`. It is no hypha's kind and no
document's: it is its asker's word for the work, and no more. A
`kind` of any other shape is no request, and its reason opens
``not a request: a sprout's kind is 1 to 32 of a-z, 0-9 and -, a
letter first, which "Build" isn't; say one that is``, where
`"Build"` is what was said: a string in its quotes, its first
letters where it is long and a backtick among them as its code
point, in no more than 40 characters, and any other value by what
it is, as `a number` or `null`. A word read as another would hand
a session a kind nobody said. The node lays it in the seed the
session is given, as `kind` there (below), whatever that seed's `v`, and
nowhere else: a `"Start"` has no such key, so a node a start is
handed on to needs no word of it, and the hash a start says of its
seed, of its words and link, stands as it was. That is all the node
does with it. It lists no kinds, counts none, keeps none and judges
nothing by one: which model does a kind of work on a machine is for
the harness of the session that starts there to choose. Where the
sprout names a `model` too, that model stands: the seed says no
kind, and the node's log says by the sprout's id `the kind of work
it hands over is left out of its seed, since it names the model its
session runs on, and that model stands`. Where the seed is left
out, the kind goes with it, and the log says `the kind of work it
hands over goes with its seed, so its session is handed none`; the
start goes on either way. `kind` goes beside `asker`, `quest` and
`quest_as` alike. A node from before the key refuses a sprout that
says it, as any field it doesn't know, naming the field, and begins
nothing. A worker's session's sprout says it on these terms too
(The Worker Socket). `mycelium sprout --kind WORD` says it to
either socket; refuses a word of any other shape before a socket is
asked, in the words above after `not a request:`; and of such a
node, at either socket, asks once more without the key, saying on
its error stream `mycelium sprout: the node here is from before a
sprout said its kind of work, so it is asked once more without it:
its session is handed none`.
`stays` is why the session the sprout starts stays on the machine
it starts on, where its asker says so: one sentence, of 1 to 240
characters with a letter among them and no control character,
counted once each run of white space in it is one space and none
stands at either end, which is the line the node keeps of it and
writes. A `stays` of any other shape is no request, `null` among
them, and its reason opens ``not a request: a sprout's `stays` is
one line of 1 to 240 characters saying why its session stays where
it starts, and this one is WHAT: say why in a sentence, or leave
the word out``, WHAT being `empty`, its count as `241 characters
long`, `with a control character in it`, `without a letter in it`,
or, of a value that is no string, what it is, as `a number` or
`null`. A why read in part, or as none, would hold a session by
words nobody said or carry one its asker meant to stay. The node
lays it in the seed the session is given, as `stays` there (below),
whatever that seed's `v` and whatever else the sprout names, and
nowhere else: a `"Start"` has no such key, so a node a start is
handed on to needs no word of it, and the hash a start says of its
seed, of its words and link, stands as it was. The node keeps
nothing of it, counts none and reads no letter of it between asks:
what a why holds a session to is for the harness of the session
that starts with it, and for whatever carries a machine's sessions
off it, to honour. It judges one thing by the word, once the
sprout's start is judged and before that start is asked: where the
start lands. A session is kept where it starts only on a machine a
person works at, since a machine made to work is emptied whole,
whatever a session on it says. This machine is one unless it was
made to work, its store naming the machine that made it and its
declaration a worker's. Another is one only by what this node
itself holds of it: a link spoke of it since the node began, as no
worker and held for no agents, and it declares nothing a worker is
held by. A sprout whose start names any other machine is refused
and begins nothing, `MACHINE starts a session that says why it
stays only on a machine a person works at, and reads THERE as
none, so nothing was started: name one with --on, or leave `stays`
out`, THERE being the machine its start names, this one among
them. One whose start names no machine, as a sprout left to
placement or one asked as needing the cloud, is refused in the same
sentence, `this sprout names no machine` standing where `reads
THERE as none` does. The log says one line of either, as of any
sprout refused at this socket once who asks is read. A sprout
asked again under a name, `once`, that the node holds a start by
is answered that start, which was judged as it began, and is
not judged by the word again. Where the seed is left out, the why
goes with it, and the node's log says by the sprout's id `why it
stays goes with its seed, so its session is carried as any other`;
the start goes on. `stays` goes beside `asker`, `quest` and
`quest_as` alike. Two known wrongs: a session whose seed was left
out starts all the same, with only that line of the log to say its
why went; and a harness from before the seed's key reads past it,
so a session it starts stays by nothing. A node from before the
key refuses a sprout that says it, as any field it doesn't know,
naming the field, and begins nothing. A worker's session's sprout
says it on terms of its own (The Worker Socket). `mycelium sprout
--stays WHY` says it to either socket, as the one line; refuses a
why of any other shape before a socket is asked, in the words above
after `not a request:`; and of such a node, at either socket, asks
nothing in its stead, since the same sprout without the word
starts a session that is carried as any other, and fails with
`this machine's node is from before --stays, so nothing was
started, since without the word its session would be carried as
any other. Ask again with --stays once that node is newer, or
without it for such a session`.
`fence` is the fence its session is declared, where its asker says
one: `"strict"` alone, as a sprout at a worker socket says it (The
Worker Socket). An agent's sprout that says it has its start declare
the strict fence, and the node raises who asks a start to the fence
it declares, here and on a machine the start is relayed to, so the
lane is a strict agent's whatever fence its asker runs in. Any other
fence is refused once who asks is read, in the worker socket's
words, `MACHINE starts a sprout in the strict fence or in its
asker's, never a looser one, so nothing was started: ask again with
--fence strict or without the option`. A known wrong: the person's
own sprout can't ask for it. The node begins the person's own starts
in no fence, so one that says `"fence": "strict"` is refused,
`MACHINE starts the person's own sprout in no fence, so one that
asks for the strict fence was started nowhere: ask again without
--fence, or ask from a cell's session, whose sprout it starts
strictly`, and never begun looser than it asked. The node's log
says one line of either refusal. A node from before `fence` refuses
a sprout that says it, as any field it doesn't know, naming the
field, and begins nothing. The command asks that node nothing in
its stead, not the start it judged itself either, and ends `the
node here is from before --fence at its own socket, so nothing was
started, since without the word a looser lane could start; ask from
a worker's session, whose socket takes it, until a build of
mycelium here reads it`.
The person's sprout
needing `cloud`, which names no fence, declares the agent fence,
`{"kind": "fence", "from": "spawn"}`. A worker machine takes the start
relayed to it as an agent's, and
keeps the agent fence it declares only where its rules for an
agent's relay hold (`"Relayed"`, [A Link](a-link.md#a-link)): a proven link, sessions
running as an account of their own, an agent fence opening nothing of
the person's, and a told command, which a sprout's is. There the
person's session starts within the agent fence's launcher as that
machine's own account, and can work in a repository as an agent's here
does; anywhere else it starts strict, as before. With no `on`, a
sprout with `needs` is placed
by them, wherever its folder is, and is never placed again here.
With no `on` or `needs`, a sprout asked on one of the person's own
machines outside the cloud, with a cloud machine in its node's reach,
is asked as one needing `cloud`, unless a rule that machine declares
gives its work a need: the sprout begins on that machine only where it
names the machine with `on`. Such a machine
is one that declares neither that it costs money nor when it leaves, and
reaches no network the node guards; one that declares nothing is such a
machine, and so is one whose file gave no answer as the sprout was
judged. A cloud machine is in a node's reach where the node has a
provider to ask for one, or holds the record of a machine that declares
it costs money. Where none is in its reach the sprout is judged as on
any other machine, since asked as one needing `cloud` it would begin
nowhere. On any other machine, with
no `on` or `needs`, a sprout whose folder is in a repository's own
checkout where the person keeps them, `~/src/<repo>` or
`~/src/<host>/<owner>/<repo>`, or in the trunk's tree of a bare
repository kept under home outside `~/src`, either fetching from its
origin, names no
machine, so placement chooses, as for any start, and new work goes
where there is room. Every other names
this one, since no other machine has its
folder as it is here: one in another tree cut from a repository kept
elsewhere (its `.git` a file: a quest's tree, a zone's), a clone
kept anywhere else, as a
quest's scratch clone is, one with no remote, or in no checkout. What
a checkout holds uncommitted isn't looked at, so work on it names this
machine with `on`. Where the machine placement chose refuses the start
with `<machine> has no folder <folder>, which the start names`, alone
or wrapped after `: `, before anything starts there, a strict start
naming no need is placed again on this one alone, at once, held to
the ground it would be placed here on, since its folder was found
here. Any other naming no machine by a need is placed again with that
machine refused (`lacks-folder`) and asked of the machine chosen
then: of up to three more so, each after the one before refused it
the same way, while more than thirty seconds are left of its time to
answer. So a worker machine that hasn't a folder doesn't fail a start
the next one has it for. Where placement then chooses this machine, the
start is placed here as one naming it, its other needs kept; where it
chooses none, or no more may be asked, the start is answered the last
refusal. However it ends, it weighs on no machine that refused it so.
All of it is within
the same start: booked once, under one wait for room and one time to
answer, with each refusing machine's load forgotten, though the day's
placements keep each. Any other answer stands, so one lost on
its way back, which may have started there, is never asked again. A
node from before `strict` begins a strict start at home and its guard
ends it, so a realm placing sprouts runs nodes that judge `strict`.
The person's sprout may cost, an agent's never. A start that may cost
and names no machine, placed on a machine heard lately but over its
room, saturated or kept lively, so that every machine heard is past
its room or kept lively, is
asked again needing `cloud`, judged to last at least an hour, and
strict where it names a folder: a cloud machine linked, heard lately
within its room, takes it, counted there. No machine is made for it,
since one made holds none of the person's checkouts and making one
outlasts the asker's wait; one made by naming `cloud` serves those
after it. Where none is chosen, or the one chosen began nothing (no
link took the ask, or it refused it before anything began, as the
limits above, the person's stop, a relay refused there or a reopening
of a session that never ended there do), it goes where placement
chose, as before; any other answer, a lost one among them, stands, and
that machine is passed over past room for ten minutes, for starts
asked as that one was, by the person or by an agent, so no agent's
passes it over for the person's; a lost answer does so only where it
had 30 seconds or more, a refusal of the one session it names (being
reopened, live, parked, held or coming back there) does so for none,
and a start already asked of it then and taken, or lost with less,
ends it. A refusal there of every start naming a session, as its
carries can't be read, stands, since that machine couldn't tell
whether the session is its own. The cloud is asked within what
leaves the start 30 seconds for the machine placement chose, and not
at all where no more is left.
Beside its first words the
session is given `QUEST_WORKFLOW_SPROUT`, the same work as data, a
JSON object such as
`{"v": 1, "link": "https://...", "from": "HARBOR", "id": "sprout-..."}`:
`v` the number 1, or 2 where the sprout names the quest its session
works, with `quest`, a string, that quest's id, which its harness
loads, making none; exactly one of `link`, a string, for a link alone,
or `words`, a string, for words; `quest_as`, a string, only in a
seed whose `v` is 1 and where the sprout names the id its quest is
made under, which its harness makes the quest under;
`persons_model`, a list as a sprout says it, only in a seed whose
`v` is 1 and where the node kept the models its sprout said the
person named; `kind`, a string, the kind of work the sprout hands
over, no hypha's kind and no document's, as the sprout said it, in
a seed of either `v`, only where the sprout said one and named no
`model`; `stays`, a string, why its session stays on the machine
it starts on, as one line and as the sprout said it, in a seed of
either `v`, only where the sprout said one; `from`, a
string, only where
`from` is an address, so its harness makes and ties the quest itself;
and `id`, a string of at most 64 letters, digits, dots, dashes and
underscores, the sprout's own, made where the `"Start"` is made (by
the node, or by `mycelium sprout` where a node from before `"Sprout"`
is asked for the `"Start"` it judged), so a session of it started
again makes its quest once. A node that knows `"Sprout"` but is from
before the id sends a seed with none, so a harness takes a seed with
no `id` as it would one whose id it never saw. The id is a hint, never
proof: any agent on the account can read a live sprout's id in its
holder's `command` and start pi with it, so a harness that finds its
quest by the id gives that session nothing an agent couldn't take with
the quest tool, and must grant nothing on the id alone. The same holds
the other way: an agent that reads the id before the session makes its
quest can make one under it first, which the session then takes up.
`from` is the asker's word, tied as said with no model in between: the
same trust the first words give it, naming a cell the asker could name
there. The seed, its id with it, is left out where the link or words run
past 16384 UTF-16 units, the most a session reads, and the first words
alone stand, so a session of it started again can't tell it made its
quest. That most is twice the bytes a worker socket takes of a
sprout's words, so no seed goes for words said there. A harness from
before it reads 4000 and drops a seed whose words or `told` run
longer whole, as it drops a shape it doesn't know: there the first
words alone stand, an id the sprout named went with the seed, and no
node's log says so, since the node sent it. The quest a sprout names
is never a key more in `v` 1: a
harness from before the second shape makes a quest from any seed of
the first, whatever more it says, and drops a seed whose `v` it
doesn't know whole, so of a `v` 2 seed its first words alone stand
and no quest is made where one was named. Where the first words are
told more than the work, as a rule's
zone or the folder it begins in instead, the seed's `told`, a string,
holds the same sentences, since a harness writes a seeded session's
first words from the seed: it says them after the work, and one from
before `told` leaves them out, as it leaves any key it doesn't know.
They are the node's note of where it begins, a rule's own words and
the places named, so they are a seed as the rest is, never a
command, and a `told` the node didn't add reads no differently, since
any agent can start pi with one. Where `told` would run past 16384
UTF-16 units, the seed is left out, as it is for words that long, and
the first words, told it, stand.
Where a seed is sent, a `from` that isn't an address is left
out of it, so only the first words name that cell. What was left out
is said once the session
has started, naming the sprout by its id, the machine it started on
and the session holding it, the `"Started"` answer's `held`, since a
seed left out takes its id with it and the id then names nothing
else: in the log of the node asked, or by `mycelium sprout` on its
error stream where a node from before `"Sprout"` is asked, since that
node knows nothing of it. Where a node of now is asked, `mycelium
sprout` says none of it, since its own id isn't the one sent, so its
asker finds it only in that node's log, by the held session its
attach line names; a node from before the id says it nowhere.
Nothing of what was left out is said for a start refused, nor for one
whose answer was lost on its way back from another machine, though it
may have started there; one that started is said even where its guard
then ends it for beginning in home. That address and that length are
what the node sends, never a guarantee: any agent starting pi can set
the variable itself, so a harness checks every field again and treats
it as a seed.
The log of the node asked says more of every sprout asked at its own
socket whose start it asks, by the sprout's id, so a search of the
log by the id finds where it went, what its seed left out and how
the proof of its session ended; one refused as it is judged, before
any start is asked, is said by one line and no id,
`a sprout is refused at the node's socket: WHY`. WHY is the
refusal's own words for the taints it names and for one that failed,
as an agent's whose folders can't be read or whose machine's declared
file has given no answer. For any other it is a clause that stands for
the refusal, and no letter of what its asker named: `the hypha it
names isn't a hypha's id` for a hypha that is no id, and else the
clause of the refusal's code,
`the cell it says its work comes from isn't a cell`,
`it says no work`, `the folder it names is a home folder`,
`the folder it names isn't one here`,
`the place it names is none here` or
`the place it names is several here`.
As its start
answers it says where it went,
`sprout ID on MACHINE, held as HELD`, the words each later line of it
begins with and before any line of what was left out, or
`sprout ID began nowhere: WHY`, in the refusal's own words, of one
refused or one whose answer was lost. As the proof of its session
ends it says the first line's words, a colon, and
`a session of it is present` or why none is, in the words its asker
is answered. Of a session present the line names none and no address
one is present as; a refusal's words are said as they are. The
person's sprout judged while what the node's machine declares wasn't
known says one line more once it has started, after any of what was
left out:
`sprout ID on MACHINE, held as HELD: what HERE declares wasn't known
as this was judged, the reading of its file having given no answer,
so no rule it declares moved this work`, HERE the node's own machine;
one whose start began nowhere says none of it.
A sprout the node asked as needing `cloud`, nothing having named a
machine for it, says one line more then too, after those:
`sprout ID on MACHINE, held as HELD: nothing named a machine for this
work, so HERE, one of the person's own machines, asked it of the
cloud`,
HERE the node's own machine again. A sprout asked at a
worker's socket is said by none of them. One a worker socket refuses
before it reads who asks, for its words, the cell its work comes from,
the quest it names or its taints, is said by
`a sprout is refused at a worker socket: WHY`: WHY is the refusal's
own words, or, where those say a typed word back,
`the cell it says its work comes from isn't a cell` or the quest's
clause above in their place. The line is said once an ask, to sixty
in the hour from the first. Four kinds of line the log says of what
a node refuses are held so, each counted apart, so one asked without
end takes no line from another: `a run is refused`,
`sprouted nothing`, and a sprout refused at a worker socket and at
the node's socket as above. As the sixtieth of a kind is said the
log says `OPENING: at most one such line a minute is said until
HH:MMZ, 60 having been said in the hour from the first; each ask is
still answered its refusal`, OPENING being the words that name the
kind: past sixty, a line of the kind is still said whole once sixty
seconds have passed since the last one said, and the others go
unsaid.
With the first line of that kind said once the hour has ended, where
any went unsaid, it says `OPENING: N such lines went unsaid from
HH:MMZ to HH:MMZ; each was answered to its asker and is in no log`,
from when the sixtieth was said to when its hour ended, and
`1 such line` of one. Each time is in UTC, the whole minute at or
after it. What this leaves: N is said late, and never where no
refusal of that kind comes after; a node started anew says sixty
more; the hour is of the time its machine ran, so one that slept
says at most one a minute for longer than the minute it said; and
why an unsaid line's ask was refused is in no log.
Where a harness reads it, the seed wins over the first words. It's a
seed, as the words are, never a command. A start made again of the
same hold runs the command its program named, or one named for it, in
the whole first command's place, and the hold gives it no seed of its
own: the seed is one word of the first command, and nothing of that
command is carried to a later one, its first words least of all. A
later start so has `QUEST_WORKFLOW_SPROUT` only where its own command
says it, or where the holder's own environment holds it, which reaches
every start as the rest of that environment does. Keeping what a
session was first handed, for a start made again as that session, is
its harness's, in what the harness itself keeps of the session, and no
part of this protocol: a hold that handed the seed on would give a
program begun fresh the sprout's ask to do a second time, and a
session come to the hold from elsewhere an ask that was never its.
Its folder is
`folder`, the checkout a link's repository has under home, or where the
asker is when that's inside a repository, never home itself, and the
session begins in it as the node names it, within home. Starting here,
the folder is judged on the disk as the asker sees it, never as the
node does, so an agent fenced from the person's folders can't have one
begun in them: each path is resolved inside the asker's root
(`/proc/<pid>/root`, its links kept inside it) and counts only where the
node's own path is the same file, and where the asker is comes from
`/proc/<pid>/cwd`. The asker is the process the kernel says is at the
socket's other end, trusted only while its start time is the one read
as it connected, so an id taken again is refused. Where that can't be
read, as on a Mac, once the asker has gone, or where the kernel can't
keep a path inside a root, the person's sprout is judged on the node's
disk from `cwd`, where the asker says it is. An agent's is judged on
no disk at all: one that asks for no repository (`folder` the word
`none`, in any case) begins in a folder of its own, which its node
makes, found no folder and moved by no rule, and one that names a
folder, a place or nothing is refused, since its view is the bound on
where its work may begin.
`folder` may instead name a place, as `"Places"` lists them: a zone by
its path, `//<path>`, a checkout from `~`, as `~/src/skiff`, or one
plain name that isn't a folder where the asker is, which is the last
step of exactly one place's name, as `reef` names `//shoals/reef`.
`folder` may be the word `none`, in any case, for work with no
repository, where it is no folder where the asker is and names no
place, either of which it means first. Such a sprout begins in a
folder of its own, `.local/state/mycelium-sprouts/<its id>` within
the home of the account its session runs as, which the node it lands
on makes (`"Start"`, above); its session is told it has no
repository. That folder is no machine's before it lands, so the
sprout goes where placement chooses, or to the machine it names,
and is never kept on the machine it was asked on for its folder's
sake. A node from before the word refuses it as `no_such_place`.
`folder` may also name a repository as a tree's record spells it,
`<host>:<owner>/<repo>`, owner and name each a plain name, where that
isn't a folder where the asker is: the part before the colon is a host
where it holds a dot, held to an origin's host letters, and the one
word `github` is `github.com`, as the harness spells its keys; any
other word is refused as `no_such_place` naming it. It begins in
`~/src/<host>/<owner>/<repo>` where that is a folder, else in
`~/src/<repo>` or the one place's checkout whose `origin` is
`<host>/<owner>/<repo>` exactly, and is refused as `several_places`
naming each checkout where several are. Where none is it begins with
none, as one asked `none` does, in a folder of its own on whichever
machine placement chooses, its session told that it has no
repository, that it was asked to work in `<host>/<owner>/<repo>`, in
small letters, which no checkout on the machine it was asked on is
of, and to clone that into its hypha's own folders first and work in
the clone: said plainly, since its asker named the repository, and
the node clones nothing. A node from before this refuses it as
`no_such_place` where none is. `mycelium sprout` asks its node for
such a spelling as it
was said, as it does a place's name; where no checkout
on its own disk is of it, it says `no checkout here fetches from
<host>/<owner>/<repo>, so it is asked to begin with none, in a folder
of its own, its session told to clone it` before it asks, and where
the node then refuses it as `no_such_place` it says after the node's
words to ask `--in none` and name the repository in the words, and
asks nothing a second time. A
zone checked out begins in it; one not checked out begins at its
checkout's top, the session told to work in a tree of its own that has
the zone, since checking it out there changes the tree for everyone in
it. Where a `prefers_in` rule moves such a sprout out of that checkout
(Declarations), it never begins there: it carries the zone as one
checked out does (a start's `zone`), and its session is told where it
was asked to begin and where to work, as for a zone checked out, and
nothing of the checkout's top. `mycelium sprout` asks for such a
zone's own folder in its checkout, as `"Places"` lists it, in place of
its name, where the sprout names a machine or a need, so another
machine's to judge, and a rule the command's own machine declares
moves it: a node from before the zone rode its start moves a folder
below a checkout with its zone, on its disk or not. With no folder
named, a link to a repository no checkout under
`~/src` holds begins in the one place's checkout whose `origin` is its
host, owner and name, or a path of groups ending in the owner and name,
and is refused as `several_places` naming each checkout where several
are, never one picked; and a
link's `tree/<ref>/<path>` or `blob/<ref>/<path>` begins in the deepest
zone checked out there that the path lies in. Words asked from no
repository that hold exactly one link, a word opening `https://` or
`http://` with any quote, backtick, `<` or `(` before it and any of
those, `>`, `)`, `.`, `,`, `;`, `:`, `!` or `?` after it left off, begin
where that link alone would, the seed still the words whole; words
asked from a repository begin there, and words holding two links or
none begin as words do.

What the judging refuses is answered `{"Refused": {"code", "why"}}`,
as a crossing's refusal is, `why` saying it in words and `code` one of
`no_work` (`say what the work is: a link or words`), `not_a_cell`
(`"<from>" isn't a cell: give its address or its hypha's id`, a
backtick in `<from>` said as its code point, `\u{60}`, as one in a
quest's word is; or, of a `quest` that is no quest's id, the words
above),
`not_here` (`<folder> isn't a folder here`), `needs_folder` (named
home: `a session begun in a home folder has none of its repository's
skills: name the repository's folder`),
`no_such_place` or `several_places` (naming the first eight). One
thing its start refuses is answered so too: `no_machine`, where no
machine of the realm takes it and none is made for it, `why` opening
`nowhere:` on each machine's reasons and going on `; and no provider
offers a machine`, `; and no offer would do:` with each offer's, or
`; <program> couldn't say what it offers:` with why, so a program
that asked for the cloud tells it from any other refusal and may ask
again without that need.
A sprout the node itself asked as needing `cloud` ends whatever refuses
it, as it is judged or as its start is asked, after the refusal's own
words and under its code:
`. No machine was named for this work, which HERE, one of the person's
own machines, asks of the cloud alone: name that machine to begin it
there.`
Its asker is answered no more than 240 letters of it: the refusal's own
words give way where it would run past, cut at the last of their clauses
that fits, and the log's line of a start begun nowhere keeps them whole.
So on one of the person's own machines outside the cloud, with a cloud
machine in its node's reach, an agent's program that asks again without
the need begins nothing: to begin there it names the machine.
A sprout the node judges the person's own login asks is never left
refused so. The node asks it again itself, naming the machine it was
asked at, as the way says, and answers as that ask is answered: the
sprout begins there, which `machine` in its `Started` says, or
whatever refuses that ask is answered as it is. The log says so in
a line of its own, after the line of the start begun nowhere and
before the second start's:
`the person's own sprout, which no cloud machine took, is asked again
naming HERE, where it was asked`.
A sprout that asks for `cloud` itself is asked again by no node, and
only the person's such sprout that names no machine is refused under
the code. An agent's, refused
`nowhere:` with no word of a provider, stays `{"Err": why}`, as
does whatever else a start refuses, and a node from before this
says these words so, with no code. A
sprout that names no folder or place, asked from no repository, its
words no link to a repository checked out here, is refused nothing:
it begins as one asked `--in none` does, in a folder of its own on
whichever machine placement chooses, its session told it works in no
repository. Where its one link's first three parts name what no
checkout on the judging machine is of, a session that begins with none
is told that too, as `<host>/<owner>/<repo>` in small letters, to
clone where that is a repository the work needs: said as a condition,
since such parts name a repository only on a forge, and the node
clones nothing. `mycelium sprout`, where its asker named no place,
then says `no checkout here is of <host>/<owner>/<repo>, where its
link leads, so it begins with none` in place of saying that it names
no place; asked `--in none` in so many words, it says neither.
A node from before this refuses it as `needs_folder`; `mycelium sprout`
says that it begins with none and asks its node for it by the word
`none`, which such a node takes, where that word names no folder and
no place from where it stands. A
zone's path that no manifest lists begins as a zone does where zones
lie under it, as `//banks/kit` holds `//banks/kit/wren`, or where a
folder stands at it in a checkout that names zones, and exactly one
checkout has it: in that folder where one stands, and else at its
checkout's top, as a zone not checked out begins. A path in a checkout
that names no zone is no place, nor is one two checkouts have. Else a
zone's path that names no place begins in the one place that ends in
the most of its last steps, two at least, as `//shoals/tools/reef`
begins in `//banks/tools/reef` where no other place ends in
`tools/reef`; `mycelium sprout` says which place it took, and asks its
node for that place by its own name. Where one place ends as it does in
its last step alone, or several end so, it is refused as
`no_such_place` naming the first eight: in `why`, and as a list
`nearest` beside `code` and `why`, each place by its whole name, for a
program to offer without reading words. Where no place ends as it
does, and of one plain name that names none, the list holds the places
whose last step is the fewest edits from its own, each a letter
added, dropped or changed, whatever the case of their letters: two
edits at most, one where either has fewer than five letters, and any
number where one holds the other and both have four letters at least;
and of those only the ones under the steps it says before its last,
where any is. None so listed is taken for it. `why` names no
command: it is `no checkout
or zone here is named NAME: the nearest is PLACE` of one; of several
that end as it does `no checkout or zone here is named NAME, and
several end as it does, so say which: A, B`; of several near by their
last step `no checkout or zone here is named NAME; the nearest are A,
B, so say which`; and `no checkout or zone here is named NAME, and
none here is named near it` where the list is left out. One plain name
that several places share is refused as `several_places` with the list
too, of the places it names. The list is left out of every other
refusal. A launcher
that offered the places on `needs_folder` is answered it only for a
folder named home. Anything else is an
error saying why, as ``MACHINE judges an agent's sprout into a folder
as its asker sees the disk, and <why it can't be read>; nothing was
started: `--in none` begins it with no repository``, of an agent's
sprout that names a folder, a place or nothing where its asker's
folders can't be read.
An agent's sprout asked while what the node's machine declares isn't
known, its file having given no answer and no reading of it kept, is
such an error too, said before anything of it is judged:
`what MACHINE declares isn't known, the reading of its file having
given no answer, so a rule it declares for where a sprout's work
begins can't be applied. Sprout again in a moment; if it goes on,
MACHINE's node's log names the file that gave none.`, MACHINE the
node's own. A rule the machine declares says where a sprout's work
begins, and judged as on a machine that declares nothing the work
would begin unmoved with nobody told. The person's sprout begins all
the same, judged as on a machine that declares nothing, and the
node's log says so by its id once it has started.
`mycelium sprout` judges the sprout on its own disk first, so it
refuses what the node would without asking it, printing the same
`"Refused"` first with `-o json`.

A `"Sprout"` is answered `"Started"` once a session of its start is
present, busy or idle and in the hold that start began, as the
presences of its machine say: within 120 seconds, and 180 more
where its start carries a zone, which a worker machine cuts a tree for
first. One not present by then, or whose program ended first where it
started here, is answered an error saying which and what came of
it. Where it started here and how its program ended reads, the error
says `it started on MACHINE as HELD, which HOW at WHEN before a
session of it was present`, then what its asker can do: under a
name, that the name stays (above); under none, `; a sprout asked
again naming another machine begins it elsewhere`, since asked again
of this machine it would end the same. Last it may say the one last
line that program drew, `; its last line: "LINE"`: 200 characters at
the most, in quotes, a quote in it and each control, separator and
format character written as its escape, so the program's words never
run into the node's own. The line is told to the asker of that start
alone, and only where all of these hold: no key was typed in its
hold, which what it drew may echo; the program did not end as asked;
the kept end says its hold began no earlier than the node counted
the start, so it is that start's; the start is still waited on; and
the kept end's tail is whole (A Held Session): its file says no
`unread` and was written half a second ago or more, the wait a
holder from before that key takes between its two writes. A kept end
not yet whole is read again each 250 ms, for 2 s at the most, and one
still not whole then is told as no line: a line or none, never an
early one. The node's log says how and when the program ended and
never the line; the rest of what it drew stays with the machine's
login, which `mycelium holds HELD` reads. A start on another machine
is told no line. Where its hold ended there before a session of it
was present, and this node's book of starts keeps how, as an
`"EndedFrom"` told it, the error is said as the book comes to keep
that end, which the node looks for each 250 ms, and not once the
wait is spent: `it started on MACHINE as HELD, which HOW there N ms
after it was held, before a session of it was present`, HOW being
`exited CODE`, `was killed by signal SIGNAL`, or `ended` where the
book keeps neither, then what its asker can do, as of one that
started here. It says no words that join or end the hold, which is
gone. One whose end the book keeps none of is waited on whole and
answered that none was present, its hold left where it started.
That `"Started"` says `address`, the address the
session was
present as, read off the watch that proved it and never one the
start's own answer came with, so what opens a cell is said only
once the cell can be opened. Where the node lists more than one
session in that hold, busy or idle, the answer says no address and
the node's log says `<hold> on <machine> shows <n> sessions, busy
or idle, so the sprout that began it is answered no address`: a
session's hold is read from its own presence's words, so which of
them is the start's can't be told. One that says so alone, before
the start's own is present, is answered as the start's. This build
says `address` on a
sprout's answer alone: a `"Start"`'s, a lend's and a link's own
say none, and a `"Started"` handed on from another machine's node
is handed on as that node said it. A node from before this says no
`address`. An end of a link from before this, and a `mycelium
sprout` from before this, read an answer that says one by the keys
they know, as each reads any key added since it was built, and say
nothing of it.

A `"Started"` says `launched`, as `true`, only where a launcher
the machine declares began it as another account: `folder` is then
the folder that launcher was asked to begin it in or, where `tree`
is said, the checkout that tree is cut from, and where it began
the node can't read. `tree`, `{"name", "zone"}`, is the tree kept
with its hold's lines, by the name its cut is given and the zone
checked out in it. One cut of a repository says `repository`
beside them, the word its cut is given, 160 bytes at most, and its
`zone` is then the empty string: `zone` is always said, so a build
from before `repository` reads the answer, and joins nothing onto
a folder by it. A `repository` beside a `zone` that isn't empty is
no tree a node here knows, and is never read as the two joined.
One that couldn't be kept there is said by
none, cut or not. A start is answered before its cut runs, so
`tree` is said whether or not the cut then makes it; a `"Sprout"`,
answered once its session is present, says none where its hold on
the answering machine was marked as begun with none, and of a
start on another machine says what that machine's node answered.
A node from before this says neither key. `mycelium sprout`
says by them, on the line that says the machine: `started on
MACHINE in a tree NAME cut for ZONE` where `tree` is said, `the
repository <host>:<owner>/<repo>` in `ZONE`'s place where it is cut
of one, else
`started on MACHINE; its launcher was asked to begin it in FOLDER`
where `launched` is, else `started on MACHINE in FOLDER`; and
where either is said it judges no folder as begun elsewhere than
asked.

A `"Started"` says `no_starter`, as `true`, only where the book of
the node that counted the start names no starter of it: an agent
asked it of that node, no session is proved to have asked, and it
brings no session that left a starter behind. No cell's later ask
ends such a hold: its own session or the person
does. The key is left out where the book names a starter and where
the person asked. A machine a start is relayed to leaves it out of
its own answer, and the node that counted the start says it by its
own book, whatever that machine said. A node from before the key
says nothing of it. `mycelium sprout` says it after where the
session began and ahead of any words that join it: `; no session
is proved to have asked for it, so it has no starter: its own
session or the person ends it`; with `-o json` it
prints the key as the node said it. `mycelium start` prints the
answer as the node said it and says no sentence of it. Two starts
are not told: an ask under a name another ask began is answered as
that first one was, whoever asks; and a carry's arrival, whose line
says it left with no starter, is answered as any start a proved
cell asked.

A `"Started"` says `fence`: the fence its hold was begun in, in the
word the node that began it says beside the hold, `none`, `fence`
or `strict`. A hold begun in no fence says `none`. A node that says
the key leaves it out only where it couldn't say the fence beside
the hold, which its log says. Only the node that began the hold
says the key: a node that hands another's answer on hands the key
on as it came and never fills it in. An answer that leaves the key
out says nothing of the fence, and never that there was none: a
node from before the key leaves it out, and so does an answer
handed on by one. A reader that doesn't know the word the key holds
reads the key as not said and the rest of the answer as it is.
`mycelium sprout -o json` and `mycelium start` print the key with
the answer, and neither says more of it.

`mycelium sprout` says on its error stream, before it asks, that
the node answers once a session of it is present. Once answered it
says the machine and the folder, and
last, before a `--join` takes the terminal, `it is present as
ADDRESS; open it with: portal --realm REALM ADDRESS (inside a
portal of that realm: :e ADDRESS)`. REALM is the realm the sprout
itself was asked in: the line is read in one terminal and typed
in another, whose shell may hold another realm, and the portal
looks for an address on one node alone. A realm that opens with
`-` is refused as asked wrongly, with exit 64, before anything is
asked, said by `--realm` or by `MYCELIUM_REALM`, so REALM is never
read as a flag where the words are typed. Where the sprout named a
`--socket` that isn't the realm's own, the words say `--socket
PATH` after the realm and `a portal on that socket`, PATH from the
root; a path that isn't letters, digits, `/`, `.`, `_` and `-`
alone is typed by no command, and the line says what the portal
is to be given. Where the answer says no address it says last that
none is said: the node that answered is from before a sprout's
answer says one, or lists more than one session in the hold, and
the answer tells the two apart by nothing. Where the address isn't
letters and digits alone, at most 32, it says the address and no
words to type, since a session's presence is its own word and the
line tells the person what to run; of one longer than 64
characters it shows the first 64 and says how many bytes more
there were. In those two cases, where the last line gives no words
that open the session, the line that says the machine and the
folder says after them the words that join the hold, since the
last line sends the person to them; where it gives such words, no
line says the words that join it. On a worker machine they are that
machine's program and its whole command, hundreds of letters nobody
types. `-o json` prints them and `--join` runs
them. With `-o json` it prints the answer as the node said
it, `address` among its keys where one was said. The worker socket's
`Sprouted` says one too, for a lane begun on its asker's own machine
as for one on a worker machine beside it, where one session alone says
its hold ([The Worker
Socket](the-socket/the-worker-socket.md#the-worker-socket)).

`mycelium sprout` ends as a failure wherever it is refused, however
its answer is printed: by the command itself, by a node's own socket
or by a worker socket, it ends 1, or 64 where its words asked
wrongly, and the refusal is the last line of its error stream. With
`-o json` the answer is printed first, as the socket said it or as
one answers what the command refuses, `{"Err": WORDS}` or
`"Refused"`, and the command ends the same, so a program that reads
only how it ended takes no lane refused for one begun.

`"Places"` lists where work can begin on this machine, judged on the
disk as the asker sees it, as a sprout is, and refused for an agent
whose view can't be read: each repository checked out at `~/src/<repo>`
or `~/src/<host>/<owner>/<repo>`; the tree on `main`, else `master`, of
each bare repository at `~/<name>` or `~/<name>/<name>`, hidden folders
passed over; and each zone a checkout's `.meta/manifest.json` names, a
JSON object whose keys are `//<path>`, each step a plain name, read up
to 8 MiB. `name` is a zone's path, or a checkout's folder from `~`;
`kind` is `checkout` or `zone`; `out` is true for a zone not checked
out, and only then `checkOut` says the command that checks it out
(`git -C <checkout> sparse-checkout add <path>`). A checkout's
`origin` says the repository it fetches from, as
`<host>/<owner>/<repo>`, its host and path as the checkout's `origin`
remote is read (`scheme://[user@]host[:port]/path` or scp-like
`[user@]host:path`), lower-cased, a trailing `/` and `.git` left off,
every step a plain name, at most 512 bytes, and is left out where it
doesn't read so: never the remote's own words, so a name or a secret
before its host is never said. Each checkout's remote is read as it is
listed, one after another, and none is kept. `mycelium places`
prints it. A node from before
`"Sprout"` answers `not a request: unknown variant` naming it, and
`mycelium sprout` then asks for the `"Start"` it judged.

`"Keeps"` says the folders the node was started with, each a whole
path, for a process that runs apart from it, in a login whose
environment needn't be the node's, to read and write where its node
does: `steers`, the sessions' steer inboxes (`--steer`); `waiting`,
the quests' waiting files (`--waiting`); `parked`, where the harness
marks each session it parks; `held`, its realm's folder of held
sessions; `mesh`, the mesh's own store (`--mesh`); `state`,
mycelium's own folder (`--state`), where its realm, claims and
ledgers are kept; `shares`, where it keeps the quests it shares,
as `{"quests", "scratch", "home"}`: the quest store, the quests'
scratch folders and the account's home, left out by a node sharing
none; and `holds`, where its own links read which machines they
hold off (`mycelium hold-off`, A Link), left out by a node that
reads none and by one from a build before it said so; an answer
whose `holds` isn't whole doesn't read. With them it says `copies`,
the name it is told the machine that keeps copies of the quests it
shares says in its hello (A Link), by which a link that comes in
refuses a far end of any other way that says it; left out by a
node told of no such machine, and by one from a build before it
said so, which an asker reads alike; and `copies_in`, the name
it is told that machine says where the machine dials this node
(A Link), by which a link that comes in lets that name in by a key
whose line says so and keeps no record of it, left out as `copies`
is; and `relays`, true where the node is nobody's worker, so each
link of its machine relays: it tells the far end of the sessions
its other links reach, a stub of each (A Link). A link that comes
in, a process of its own, tells stubs only where its node says so;
it is left out by a node that is another's worker and by a node
from before the key, which an asker reads alike, as relaying
nothing. A folder the node was told
from where it stands is said from
the root, as the node reads it, with no link followed, since its
asker stands elsewhere; one that can't be, or whose name isn't UTF-8,
which no line holds, refuses the ask in a line naming it and what it
holds, which the node's log says as it starts too, each such folder
named. One such folder refuses them all, since an asker told some
would work the rest out for itself. The folders are worked out once,
as the node starts. One folder is said as `state`: a node whose
shares keep their ledgers in another refuses the ask the same way,
naming both. Every node that answers says each of the six folders
before `shares`, so an answer lacking one doesn't read, and `shares`
where it shares; an asker told no `shares` shares nothing, and works
no place to share from out for itself. A later node may say more,
which an asker passes over and must do without. It says paths
and that one name, and nothing kept in the folders, so it is
answered to whoever reaches
the node's socket: any process of the node's own account, an agent's
in a fence among them, which learns where the folders are and what
that machine is named, and gains
nothing its fence withholds. A node from before it answers `not a
request: unknown variant` naming it; any other refusal is of a node
that knows the ask and can't answer, which gives its asker no leave
to work the folders out for itself. Nor does a node that is reached
and answers nothing, as one still reading its sessions as it starts
answers nothing until it has.

`"Guarded"` says the networks the node was started to guard, each
by its name, in the order the node was given them, one given again
once, and an empty list where it was given none. A node is started
to guard a network by `--guards NETWORK`, once for each. A name is
one of the letters a to z in either case or a digit, then those,
dots, dashes and underscores; a start line that names one
otherwise, as two in one word or one with a blank do, is refused
as the node starts, in words that show the name and end by the
start that works. A word of a dash and more that stands apart from
its `--guards` never reaches that refusal: the start line's own
reader takes it for a flag, and refuses it or reads it as that
flag in its own words. A dash alone is refused as any other wrong
name is. The shape is the start line's own rule, and a machine's
word of what it reaches is held to none, so a network a machine
says by a name of another shape is guarded by no start. A node
started to guard a network says each in its journal as it starts,
once, after it has started itself again where its unit's words
have it do so; one started to guard none says in one line there
that it guards only the one network the source names, since a
start that lost its names would otherwise show nowhere. A build
from before the word ends at it as at any word it doesn't know, so
a unit's line says it only where every build that unit may start
knows it. A machine says what it reaches and never which networks
are guarded: that is the word of the node of whoever judges it. A
judge asks two questions of a machine that says it always reaches
a network, and never one. Is it held to a worker's rules, as one
lent or paid for is: yes where the judge's node named that
network, and yes for any network where that node gave no answer,
since which it guards can't then be told. Is it given a worker's
standing, which opens what only a worker is given, as a worker
machine's fence for a session begun below a hold there and its maker's
word for a start are: only where the node named that network, so by a
node that gave no answer only for the one network told of next.
One network is guarded whatever a node answers or doesn't, until
every node's start names it: the source names it, and each judge
holds a machine that always reaches it to a worker's rules and
gives it a worker's standing, with an answer or with none. A
network a node named does both, so a start line names no network
that a machine of the person's own always reaches. Held to a
worker's rules by its reach are: what a carry's ground takes a
machine for; the quests above those shared with it, which a link's
end withholds from it; what the end of a link refuses to be asked
by an end that didn't make its machine and isn't known to be one
of the person's lasting machines; what a worker's end tells a
held machine of its own sessions and sends it of their lines,
unless that machine made the worker: no more of them than it tells
a worker, each as a worker beside it reads one, and no line a
worker can't use or whose sayer it is left untold of, until an
answer judges the machine or it declares what no reach holds,
which is then told and sent the rest
where it is judged one of the person's own and no more where it is
judged a worker, a session it was told before the hold ending
there for no hold and a line kept from it held by no hour within
the count the link's page gives, and which saves what is said and
guards nothing, a machine that says no reach being told whole; and
in placement its refusal of work that names no worker and the pin
of work asked on it. Not held by it is what an end keeps of a
machine that is itself held: each
session that machine says is kept as told until an answer judges
it, since nothing asks it again for one left out. Nor is what an
end whose own machine is held tells and keeps: it tells every
session whole and keeps every one it is told, a worker's among
them, as an end yet to learn what its machine declares does, for
as long as its node gives no answer, since no answer would bring
back a session it left out, said ended or let go. Given by its
reach are: two machines
read as workers beside each other for a carry; a worker machine told in
the table of machines; one that rests on the dial of one beside it; the
quests above that a wait for a shared quest to reach it counts as
withheld, since for a wait that is the answer that ends it sooner; the
preference a sprout begun on it gives up, which a node rules by its own
word and a command reckons only to tell where its node began one; and in
placement the network that names a worker and the machine whose name
lifts a pin. The end of a link takes a machine that is held and not
given as held by its reach, which is not known to be a worker. Of each
thing an end is asked it answers what it answers of one yet to say what
it declares, so nothing a worker's standing opens is opened by a missing
answer, but for these: a held end refuses what a worker's end refuses to
be asked, as above, one yet to say its machine among them, and
keeps no word said back to it under a worker's label; a worker
tells a held machine few, as above; and a
lasting machine shares with a held one in a way of its own, so the
link ends to begin again once an answer makes that machine a
worker or one of the person's own. The end keeps a machine held
through a declaration that reads as nothing, as it keeps a worker,
and says in its log, and in what it refuses, that its own node's
answer is what is waited on and who to ask where none comes. The
node's own judging is handed the node's own word, which always
answers, so there the two are one question: of a take it judges,
of the maker it keeps, of a worker machine at its worker socket, of a
sprout begun beside one and of a build it passes on. A network a
machine only probes for, or was last found to reach, counts only
where a carry's ground is judged: it keeps a worker, and a machine
its node names for agents, from being taken as ground of the
person's own in the cloud, as any network does there where the
judge's node gave no answer, and makes none a worker. The node's
own judging reads what it was started with and puts no ask, and so
do a carry's hands the node makes. The end of a link the node did
not start asks its node at its socket as it starts and again each
time a node answers that end's asking of it, of what runs as its
own account alone, and hands the last answer it read, or that it
has read none, to each carry as that begins. A command asks at the
socket it reaches its node by: one that draws the realm's machines
or places kept starts again, once each time it runs; one that
judges a sprout's folders, once, where its machine declares
something; one that carries a quest, once as its hands first
judge. What watches whether a shared quest has reached another
machine asks once, at the first look that judges that machine by
the node's answer of its machines, and not at all where no look of
the wait does. A command, and such a watch, keeps what it read, an
answer or none, for as long as it runs. The end of a link outlives
a start of its node, and a node started again may guard other
networks. So each time a node answers the end's asking of it,
whether it lets the end carry its asks or refuses them, the first
answer as the end begins among them, the end asks again, one ask
at a time. An answer it reads takes the place of the one it held:
what it next says of its own machine, at its next keep, and what
it next hears another machine say of itself are judged by it, and
what it judged before stands until then. An ask that reads no
answer leaves the answer it held standing, since a node too busy
to answer still guards what it said and the end can't tell it from
one that won't answer; an end that has read no answer yet holds
every machine that says a reach to a worker's rules and gives a
worker's standing by its reach only to one that reaches the
network the source names, as a command whose ask read none does; a
watch whose ask read none counts no quest above as withheld by a
reach but that of the network the source names. An end whose last
ask read no answer, as a node too busy to answer in time leaves
one, asks once more at each keep of its link, apart from the keep,
until an ask reads one. No frame of a link carries the ask, so no
node is asked it by another machine. It says names and nothing
kept on the machine, so it is answered as `"Keeps"` is, to whoever
reaches the node's socket. A worker machine's worker socket answers it
as a read of the realm (The Worker Socket), in the node's own words, to
a hold that reads the realm, so a command a session held on a worker
machine runs judges by its node's networks where that answer comes whole
inside the time a look at a node's health waits, and as one whose
node gave no answer where it doesn't; a hold refused the realm is
refused this with it. A node from before it answers `not a
request: unknown variant` naming it; its asker reads that, any
other refusal and no answer alike, as no answer, and one that
holds no earlier answer judges as an end that has read none does,
for as long as that node runs. A command whose ask read no answer
says so to whoever ran it, in one line that ends by what may be
asked again once the node answers and who to ask where it never
does, and what refuses a carry to a worker that takes none says
that where its judge read no answer any network the machine says,
probes for or was found to reach counts as guarded, and that the
carry may be asked again; the end of a link says, in the log of
the machine that dialled it, when an ask of its reads no answer
where the one before read one, or as it starts, and when an ask
after reads one. One name stands in the source until every node's
start names its networks, and no other network is guarded but by a
node's word.

`"TakenUp"` says the hyphae the node took up from the workers
that began them, by id. A hypha a worker's session made arrives on
the machine that takes it up as it stands, its README saying it is
worked on, and reads so once the worker and its sessions are gone:
nothing in the hypha says it was left behind, and nothing writes
that into it. What tells it is what the node alone holds, and this
says it: `"began_on"` the worker that began the hypha, the one
whose mark of it is the oldest where a carry marked a second;
`"taken_up"` when the node took it up; `"last_write"` when the
node's ledger of it or the ledger's lines last moved, whichever is
later, and `null` where it keeps no ledger of it, as of a hypha it
shares no longer; and `"named_by"` the address of each session the
node knows that names the hypha as the one it works on and hasn't
ended or is parked, in order, one out of reach among them, an empty
list where none does. `"made"` is when the answer was made. Each
time is said in whole seconds and ends in `Z`. The node
judges no hypha left behind by these: its reader draws that. A
hypha the node made itself, one a person's act gave it and one
whose taking up failed part way are not among them, so an id
absent is a hypha the node took up from no worker. A mark or a
folder of marks that can't be looked at is passed over, and the
answer names what could be read. Nothing is shared, stopped or
moved by asking. It is read from the disk at each ask, every
worker's marks listed and each mark and its hypha's two ledger
files looked at, none opened, and a mark is kept for good: so
what an answer costs grows with the hyphae ever taken up, and it
is made apart from the node's one thread. A session on a worker
asks its own machine's node through the worker socket, and is
answered of that node. A node from before the word refuses it as
any word it doesn't know, and the command that prints the answer's
own object as one line fails there, saying that nothing was read
and that the node answers once a build that holds the word runs.

`"Fork"` starts a new session from one of this machine's, as
`mycelium fork <session> [-- words]` asks, but for a session in a
hold kept as a rehearsal's, whose fork is refused since it would
join its source's hypha (a start's `rehearsal`, above): `session`
names it by its id
or address, and `words`, where given, are the new session's first
prompt, refused where empty or opening with `-`, `@`, `!` or `/`. An
address names each session listed by it, and only where none is, the
one that says it and whose own address it is: a session says its own
address, the last eight characters of its id with the dashes aside,
its whole life, while the one it is listed by follows the quest it is
on, and a session that says no such address is named by one nowhere.
Any other address it says is a quest's, which names a session only
while one is listed by it. A
session that runs only on another machine is refused, naming the
machine whose node keeps its log, as is a name several sessions here
go by. Who may fork is judged as a reopening is: the person, or an
agent on the session's own quest, that started it or whose
orchestrator did; anyone else is refused, `a fork is judged as a
reopening`. The node copies the session's log from pi's sessions
folder to `.fork-<id>.jsonl` beside it, readable by its owner alone.
An idle session is copied whole; a busy one ends at the last assistant
reply not waiting on a tool, so its turn still running is left out.
Several logs of one session are refused, naming them, and a copy an
hour old, left by a node stopped mid-fork, goes at the next fork. It
starts `pi --fork <copy> --session-id <id>` held, in the folder the
session ran in, counted against the hourly starts as new work, in a
fence no looser than the session's own or the asker's, and loading
the session's quest. It answers once the new session's presence is
held, waiting up to 120 seconds, and removes the copy whether the fork
works or fails. One not present by then is ended. Until then, while
the node that made the copy runs, a restart of its holder forks the
copy again. Once present, before its copy
goes, it is named to resume as `pi --session <id>`, in `<id>.resume`
beside its hold's record, so its holder resumes it after a restart
rather than forking a copy that is gone; one that can't be named is
ended, failing at `present`. That stands in for the fork's own command
and no more: a command the session names as it parks, as a carry's
join is, wins over it. Pi is let fence
itself on a fork only of a copy this node made and still holds, as the
very file it made. A fork on another machine, `--on`, is to come. A node
from before `"Fork"` answers `not a request: unknown variant` naming
it.

`"Regrow"` begins a session of this machine again on its own
conversation under a new hold, as `mycelium regrow <session>` asks:
the same session id, no fork and no new one.
`session` names it by its id or the address its hold's line keeps,
in 1 to 128 bytes, and one of none or more is refused whole, `a
regrow names one session, by its id or its address, in 1 to 128
bytes, and this one is N bytes long: nothing was looked for`. The
ask says nothing else: a key beside it is no ask at all.
Where it begins is what this node kept of its last hold, in that
hold's line (What Is Kept): pi's bare resume of the session, in the
folder and the tree the line names, on the model it ran on, in the
fence it ran in and strictly where the line says none, started by
the launcher and with the kit the machine declares today. It is the
start a boot's return asks, booked as the node's own bringing back of
the session, so it is counted and refused as that start is.

Who may ask: the person; a session of this machine that isn't
strictly fenced, of any session here, through this socket or its
node's worker socket (The Worker Socket); and the node itself, of a
hold its own judge found not presenting. A strictly fenced asker is
refused `a session that runs strictly fenced regrows none: it may
read text a stranger wrote, so nothing it asks ends a hold. Tell the
cell that started you which session is gone, as a finding`. And
another machine's node, of a session here, over the link between
the two (`"RegrowFor"`, below).

Where no line here names the session and this node knows it for
another machine's, by a row of its state or else by the newest
start its book keeps of it, the person's ask and a cell's are
carried to that machine's node, over the link between the two
machines and by no third (`Regrow`, A Link), and what that node
answers is this ask's answer: the session regrown there, or that
node's refusal in its own words, whose ways are that machine's.
The ask says who asked here as this node judged them, and the cell
it proved asks. It is asked once and waited on 225 seconds. Where
no link reaches that machine nothing was asked, and the refusal
says so, `SESSION is a session of MACHINE, whose node wasn't asked:
WHY. Ask it there`; where that machine's end of the link is from
before the ask, `MACHINE's node is from before a regrow could be
asked of it over a link, so it was asked nothing: ask it there`;
and where the ask went and no answer came, ``MACHINE was asked to
regrow SESSION and no answer came: WHY. It may have: `mycelium
sessions` says whether it is present``, since it may have ended a
hold and begun another there, and nothing asks again by itself.
The node's own judge and an ask another machine carried here are
carried nowhere.

It regrows none, saying why, where:

- no line here names the session and no other machine is known to
  keep it, or the lines of two holds each keep it. A line stands
  while its hold lies. One whose hold ended with nobody asking is
  laid aside two minutes on, for a day, and a regrow that finds no
  line of the session it names takes the newest laid aside of it
  back and goes by that (A Held Session).
  So a session whose hold ended as asked, or more than a day ago,
  is regrown by nothing here;
- its cell lives or left, as a boot's return reads that: it is
  present here or on another machine, another session stands by its
  address, or it was carried away;
- it ended itself: the newest of its lines among the kinds `end` and
  `carried-on` in the record its harness keeps of its sessions' own
  ends (`pi/agentic-harness.pi/fallow/<day>.jsonl` in the state
  folder of the account its sessions run as) is an `end` whose `by`
  is `itself`, written since its hold began. Any command of that
  account may write there, so a line proves nothing either way: an
  `end` refuses a regrow and a later `carried-on` takes that back,
  whoever wrote either;
- its hold was ended as asked, by anything but a regrow;
- another regrow of it is under way on this node, which waits up to
  180 seconds for its session to present: a second ask would begin
  the session twice or end the hold the first just began, so it is
  refused until the first has answered;
- the person stopped agents' starts and it ran in a fence, or a cell
  or another machine's node asks, since each is an agent's start, or its
  line's tree or fence isn't believed, each read before any hold is
  ended. The person's own regrow of a session that ran in no fence is
  held by no stop, as a boot's return of one isn't;
- this node set out to regrow it three times within the hour, which
  the refusal says with the time the next may be asked. A regrow
  that ended no hold and whose start began none is none of the
  three, so one refused the same way each time it is asked spends
  no later ask.

A hold of the session that still lies here is ended only on the word
of the one judge of a hold whose program is not presenting (The
Worker Socket): that its program has run with no session presenting
for that judge's bound, the same for a regrow as for the notice the
node gives of such a hold. The regrow has no shorter grace of its
own, so no ask cuts a pi that is still reading its log. Where the
judge says the bound isn't up, the refusal names the instant it is
judged at; where a session presents in the hold, the hold is parked,
or this node saw no session leave it to count from, as after the
node's own restart, it is refused in those words and nothing is
ended. A hold whose session the node before this one left is judged
as that node's start is 45 seconds old, and for 30 seconds past
that it is ended for no regrow: a session that lives tries a new
node again within them, so the refusal says when they are over, and
the first ask from that instant ends the hold. The refusal of a hold
still counted says the session by the two ends of its name where
that is longer than 16 characters, the hold likewise past 12, and
the instant to the second, so it is one line under 240 characters.
A hold so judged is ended as `mycelium holds <id> end` ends
one, its program with it, and the regrow waits up to 15 seconds for
the presence the node kept standing in it to go.

The new hold's line is laid of the old one before the old one is
taken away, so a line names the session at every instant. It answers
once the session is present in the new hold, waiting up to 180
seconds: `started` is its start, `address` the address it is present
as, `ended` the hold ended for it, left out where none was, and
`took_ms` the milliseconds from the ask to that presence. Where
`started` says a `tree`, the session begins in that tree, at its
zone where it names one, and not in `folder`, which is then only
the folder its launcher was asked to begin it in. One not
present by then is refused naming the new hold, which is left as it
stands. The session is told as its new hold begins, by the address
its line keeps, so the harness that starts in that hold finds the
word there, and again once it is present where it presents under
another address: a steer from the machine whose `act` is `regrown`,
saying that it was regrown, when, at whose asking, into which hold,
and of the hold that was ended; what it had under way in the old hold,
its commands and what it sensed, went with that hold and is its
harness's to say and lay again. Where a regrow ended a hold and the
begin after it was refused, the line of that hold is kept as of an
end nobody asked (A Held Session), so a regrow asked again goes by
it. A begin refused since this machine has no folder its start
names, where a folder on the way there is closed to the node's own
account, is refused as closed, naming the folder that stops it and
who opens it, and no folder to ask again with, since a regrow names
none: `` tern can't begin this in /srv/reef/deck, since its node
holds it as account 1000 (mycelium), which can't enter /srv/reef; it
is begun once /srv/reef is opened to that account on tern, which is
for whoever keeps tern to bring about: a session that meets this
tells its orchestrator, as a finding ``. The node can't tell a
folder it may not look at from one that is gone, and one only
closed is mended by opening it, after which the regrow asked again
begins. What was regrown within the hour and
which holds a regrow ended are kept by the running node alone, so its
restart forgets both, and reads such a hold as ended as asked. A
node from before `"Regrow"` answers `not a
request: unknown variant` naming it, and nothing is ended or begun.

`"RegrowFor"` is a `"Regrow"` that the node of the machine `from`
asks of a session here, handed on by the end of this node's link
with that machine (`Regrow`, A Link): `session` as a `"Regrow"`
names it, `by` who asked there, `"Person"` or `{"Agent": FENCE}`,
and `asker` the address of the cell that node proved asks, left out
where it proved none. A key beside these is no ask at all. It is
taken only from that end, proved as the asker of an `"Unbegun"` is
(below), on a machine whose sessions run as an account apart from
its node's, as a worker machine's do: a session's process can say a
link's words at this socket, and would name any machine. So a node
whose sessions run as its own account regrows none so, `HERE
regrows no session at another machine's asking: its sessions run as
its node's own account, so nothing here tells a link's end from any
other process. Ask it there`, and any other asker is refused `HERE
regrows a session for another machine only as the end of its link
with that machine hands the ask on, and this asker isn't proved
that end`. One that names a session past 128 bytes or an asker
that is no address is refused, `HERE takes no regrow that names a
session past 128 bytes or an asker that is no address`, and so is
one said to be a strictly fenced session's, `HERE regrows none for
a session that runs strictly fenced, on this machine or another: it
may read text a stranger wrote`. What passes is regrown as a
`"Regrow"` asked here is, by this node's own line, judge and
counts, and answered as one: what the other machine says of who
asked buys nothing here. It is weighed as a cell's ask whoever
`by` says asked, so the person's stop of agents' starts holds it;
the session is told that the machine `from` asked, and whom that
machine says asked it; and it is carried on to no other machine.
So a worker machine's session is regrown from the machine that made
it, and a session on a machine whose sessions run as its node's own
account is regrown only there.

Where the judgement stops. It reads the asker's mount view only, so a
fence made of Landlock or file permissions is judged as though the
folder were reachable. The folder is judged by its path and begun in by
that path a moment later, so a folder the asker can write could be
swapped for a link in between. On another machine, the folder is that
machine's, and its node starts it as a strict `"Start"`, which judges
only that the folder is there, so one it can't enter or write still
starts; a `"Start"` asked for directly judges none, beyond that where
it's strict. A `"Sprout"` is the
bound only for an asker that says one. The asker's start ticks are read
when the node begins serving its connection, not at the accept itself,
so an id taken again in that moment would pass; that is out of reach in
practice.

`"Steer"` puts `steer`, in the harness's own shape (`text`, an `act` of
`pause`, `resume`, `fill`, `stop`, `close`, `carry`, `ordered-carry`,
`move`, `answer`, `park`, `again` or `laid`, a carry's `to`, the
machine it goes to, with an
ordered carry's `why` and `by` (as A Node Tells a Session to Carry
Itself says),
or a move's, `attended`,
`background` or `pi`, an answer's `want` or `look`, the ask or the look
it answers, with a choice's `value` or, for a want, the person's words
as `other` or `"cleared": true`, and which showing of it as `raised`,
`at`, `from`, a
talk's `id`, and of words with no act `now` or `no_turn`, each only
as `true`), into the
steer inbox of the session going by `address` on the machine it runs on:
`~/.local/state/pi/agentic-harness.pi/steer/<ADDRESS>/`, or the folder
`--steer` names, under a temporary name renamed to end in `.json`. An
`ordered-carry` is the node's own line: said here it is refused and
written nowhere (A Node Tells a Session to Carry Itself). A
`park` says when it was asked as `at` and carries only `at` and `from`
beside its act, or is refused; the session parks itself as it reads
it. A node wakes no session already parked for one dated no later
than its own clock, and writes it nowhere where that session rests
parked (below).
An `again` asks the session to begin again on its own conversation:
the same program, the same session, started afresh by its hold. It
is shaped as a park is, `at` and `from` beside its act and nothing
more, and is refused with anything else in a park's words, named for
itself. The node only delivers it. The session's harness judges it
as it judges a harness laid on its machine: where its checks pass it
names its hold's next start itself (`AgainOwn`, The Worker Socket)
and quits as parked, and where one refuses it stays as it was; either
way it says so to whoever asked, by a message to the address `from`
names. A cell signs it with its own address, as it signs a `pause`.
It opens no talk, as a park opens none. A node wakes no parked
session for one, whenever it is dated, and writes it nowhere where
that session rests parked, as a park that asks what is already so:
a parked session runs no program to begin again, and begins again as
it wakes. An `again` is not a regrow, by which a node brings back,
under a new hold, a session whose program no longer presents. Every
node a steer passes judges its act, so an `again` reaches a session
only where each node on its way knows the word; an older one refuses
it as an act that is none.
A `laid` tells a session that an ask it raised for the person lies at
the person's side, said once by whatever lays it there. It names that
ask as its `want` and which showing of it as `raised`; it answers
nothing, so one naming no `want`, no `raised` that is a count, or a
`look`, a `value`, `other` or `cleared`, is refused in words of its
own. The node
only delivers it. It asks nothing of its session, so a node wakes no
parked session for one and counts it as no steer that waits; but it
tells the session what it doesn't hold, so it is written to the inbox
of a session that rests parked, which reads it as it next wakes. A
node from before the act refuses it as an act that is none.
Words with no `act` say when their session reads them. With
`"now": true` they go into its turn under way; with neither word
they wait for that turn to end and take the next. With
`"no_turn": true` they ask no turn: the session reads them with its
next turn, whatever brings it, and takes none for them. Each is said
only as `true` and only of words, and the two never together:
otherwise the steer is refused whole, saying
``only words ask no turn, as `"no_turn": true` ``,
``words are said now or ask no turn, never both`` or
``only words are said now, as `"now": true` ``.
A `no_turn` that isn't `true`, or that is said beside `now`, is
refused only on words that don't claim the person.
Words that ask no turn are written to the inbox
saying so, by the node first asked and by each link's far end they
cross. A node wakes no parked session for them and counts them as no
steer that waits, as it does a `laid`, and writes them to the inbox
of a session that rests parked, which reads them as it next wakes. A
parked session's holder wakes it for none of them either, whatever
its `<id>.steers` says of words (A Held Session). A node from before
this word drops it and says nothing, at a link's far end as where
the steer was first asked: the words are written without it, wake a
parked session and take a turn, as any words do, and nothing is
refused, so whoever says them can't tell. A holder from before it
wakes its session for words that say it.
Words that claim the person keep their turn. Where a steer of words
whose `from` names nobody, `joel` or `person`, in any case, says
`no_turn`, whatever the field's value, the node whose socket takes the
steer drops the field and tells the words as it would without it. They
wake a parked session and take a turn, and nothing is refused for the
field. A link's far end drops it too where a node from before this
handed the steer on. The log counts each such steer on a line opening
`` `no_turn` dropped from words that claim the person `` that names the
surface the node proved asked it, or that a link handed it over: each
of the first twenty since the node began is said, and each hundredth
after, with its count. A node from before this keeps the field on such
words. A writer leaves `no_turn` out of words whose `from` claims the
person, whether it says them to a node or lays them as an inbox file
itself. A parked session's holder reads an inbox file as the harness
does (A Held Session), and wakes its session for none that says
`"no_turn": true` with no `act`, whoever the file says it is from.
A steer that is an answer or words may say `kept`, where the person's
lists kept the answer it holds and hand it later than the person
gave it, so that its session reads it as given at that second and not
as a line typed when it was handed. It is an object of three words and
no other. `given` is when the person gave it, written as `at` is.
`since` is the `since` of the ask it answered, letter for letter as
that ask's session showed it (its `kind`, `since` and `said`), so it
is the ask's own start and never since when the answer was kept: one
line of at most 200 characters. `hash` is sixteen hex digits that sum
what that ask said, as whatever kept the answer sums it. `since` and
`hash` may each be left out. It is written with the rest where it is
shaped so; of any other shape, or beside any other act, it is passed
over as a field of no name is, and refuses no steer. It is one more
field of a line the node writes anyway and goes with that line, so
the node keeps nothing new between asks, and the node reads nothing
by it: it wakes, parks and orders no session for it, and takes or
turns back no answer by it. A steer that says `kept` at all, in that
shape or any other, is never written as typed: `"typed": true`
beside it is passed over, whoever asked, and the steer is refused for
neither word, since words typed read in their session as a line typed
as they arrive, which an answer kept was not. A node from before the
word writes the steer without it, so its session reads the answer as
given when it was handed.
Known wrong: a pick passed on for a session another machine's node
told of (`SteerPassed`, The Person's Marks) says only what a pick
says, so one that was kept goes without the word.
A steer whose `from` is `machine`, in those letters, may say `by`,
the program of the machine's that wrote it: a lower-case letter, then
at most 39 lower-case letters, digits or dashes, as the harness keeps
it of such a steer and of no other. It is written with the rest
wherever the steer is written, which a wake never is; a park that
says it is refused whole, as before; and an ordered carry's `by` is
who ordered it, of any shape, as before, where the node lays it and
`from` itself. The node proves neither word: whoever may steer may
say them. In any other steer from the machine a `by` of another shape
is refused, saying `a steer from the machine names the program that
wrote it, as`, unless a `why` stands beside it. A `by` beside any
other `from`, and a `why`, outside an ordered carry are refused as
before, saying `only an ordered carry says who ordered it and why`,
which is what a node from before this word answers
a machine's `by` too, a link's far end as the node first asked: the
whole steer is refused and nothing of it written, so a program asks
without `by` of a node not yet at this word. An answer's `raised` is
which showing of its ask or its look it answers, the count the
session's presence says of it, and is written with the rest where it
is a whole number from 1 to 9007199254740991, the most the harness
reads as a count. One of any other shape, and one beside any act but
`answer`, is passed over as a field of no name is and refuses
nothing: the answer is written without it, and what its session makes of
an answer naming no showing is its harness's.
A node from before this word passes every `raised`
over so, at a link's far end as where the steer was first asked, so
nothing is refused for it and no order of nodes is owed.
An answer gives one of three things and no two of them: a choice's
`value`, the person's words as `other`, or `"cleared": true`, which
gives neither. Its ask is cleared with no yes and no no, and what its
session does with that is its harness's. A cleared answer names a
`want`, never a `look`, and which showing it clears as a `raised`
that is a count; it says `cleared` only as `true`, and no `value` or
`other` beside it. Otherwise the steer is refused whole, saying
``an answer is cleared only as `"cleared": true` ``,
``a cleared answer gives no choice and no words``,
``only a want is cleared, never a look`` or
``a cleared answer names the showing it clears, as `raised` ``; and
`cleared` beside any other act, or none, is refused as a `want`
there is. The node writes a cleared answer and wakes a parked
session for it as it does any answer, bearing who asked as any does.
It grants nothing. It is no pick of a shown choice, and a node asked
to pass one on for another machine's session passes it on as it
does a pick, on terms of a clearing's own (The Person's Marks,
`SteerPassed`); a node from before this turns it back as no pick.
It is no line the person typed,
since `typed` is said only of words. And the command a node runs for
a secret ask (A Worker's Secret Ask) is neither answered nor ended
by it. A node from before this word refuses it, at a link's far end
as where the steer was first asked, saying
`an answer gives a choice's value or the person's words`, and
nothing of it is written.
A steer's `surface`, beside its `address`, is which of the person's
surfaces asks it, as its asker says it: one word as a sprout's is
(`"Sprout"`'s `surface`, above), proved as a sprout's is, of the
same program in the same unit, or `"portal"` of the portal. Where
the node proves it and writes
the steer into an inbox on this machine, the line bears who asked
under a key of its own, `"asked": {"by": "person", "surface": WORD,
"at": MS}`, MS the node's clock in milliseconds as it laid it, and
the answer says `"surface": WORD`. The key is the node's alone to
lay: an `asked` among a steer's own words is passed over as a field
of no name is. A word the node can't prove is dropped and refuses
nothing: the steer is told as one that named no surface, its line
bearing no `asked` and its answer no `surface`. A `surface` said as
no text, or twice, is no request at all, as any ill-typed field is.
The log says one line of each steer that says a surface, before
anything else of the steer is judged, so whether it is then told or
refused: the sprout's three lines, opening `a steer` where those
open `a sprout`, each WHY the sprout's own. A wake leaves no line,
so it bears none; and an ordered carry and a session's own carry,
which the node writes itself, bear none. Each of those is answered
no `surface`, though the log says its line. A steer that goes
through a link to a session on another machine bears no `asked` on
its line either, which the far end writes: where the node checked
who asked and proved the surface, its link says the word to that
end (A Link, `Steer`), and where this machine made that one its
node's mark of the steer bears it (The Person's Marks). The answer
says `"surface": WORD` once that mark is laid, and no `surface`
where none was: from a machine this one didn't make, of a steer
that names another writer, where that node laid no mark in time,
and from an end built before the word, which drops it unread. A
steer a page asked crosses only so marked: the link sends it to no
end built before the word, and the far end refuses it where no
mark of it was laid, each saying the way (A Link, `Steer`). A
node from before `surface` passes it over
as any field it doesn't know, tells the steer and answers no
`surface`: an asker reads from the answer whether its surface was
laid, and asks nothing again.
A steer's `typed`, among its own words as `"typed": true`, says the
person typed those words themselves at a surface of theirs, away from
the session's own window. Its session reads such words as a line
typed in it, where words without `typed` come from outside, so the
word is the node's alone to lay and it lays it only on proof. At its
own socket the proof is that it saw the person's own login ask, the
`checked` a link carries (A Link, `Steer`). At a link's far end it is
that the sending end said `checked` and is the machine that made this
one, over a link a key proved, as a here-mark is kept. Proved, the
line written bears `"typed": true` beside the steer's own words,
written by the node itself, and a node sending the steer through a
link sends the word with it. Unproved, the steer is refused whole and
nothing of it written, where a `surface` the node can't prove is
dropped: told without the word, the person's line would read as a
stranger's and nobody be the wiser. The socket says `this line says
the person typed it, and this node didn't see the person's own login
say it`, and a link's far end `a line the person typed crosses a link
only from the machine that made this one`; one a worker's end sends
is refused as every steer of a worker's is. It is said only of the
person's bare words: beside an `act`, or a `from` naming anybody but
the person, the steer is refused, saying `only words of the person's
own are said as typed`, and said as anything but `true`, saying `a
line the person typed says`. Each refusal ends on the way round it:
the same words without `typed` are told as words from outside. The
answer says nothing of the word, so it reads as any steer's. A node
from before `typed` passes it over as a field of
no name, at a link's far end as where the steer was first asked: the
steer is told, its line bears no word, and its session reads words
from outside. An asker can't tell that from the answer; the session's
own record says how the words were read.
The session going by `address` is one listed by it, or where none
is, the one that says it and whose own address it is, the last eight
characters of its id with the dashes aside; what is said lies in the
inbox of the address asked either way, which that session reads as it
reads the inbox of each address it says. An address a session says
that is neither is a quest's it was on, and reaches no session by that
alone.
A `carry` is refused by any address but the one its session is listed
by, naming that one, since carries are kept and told together by it.
A session on another machine is steered through the link reaching it. A
parked session counts as running on its machine, since it reads its
inbox as it wakes, so what is said is there before it is woken. The node
of that machine, where it is the one that was asked, then wakes it,
when it parked this boot, by writing its holder's
`<id>.wake`: the holder's it knows, else the one the session's presence
names as `wake`, taken only as a holder's in a realm's `.held` folder
beside its own. The far end of a link writes the inbox and no wake:
there the session's holder wakes it as the steer lands, where the
hold's `<id>.steers` names it as one that wakes (see A Held Session);
as the harness writes that file, a `pause`, a `stop` or a `park` a
link carried wakes none and is read at the session's next start.
For a `park` whose `at` reads as a time no later
than its own clock the node writes no wake, since it asks what is
already so. Where each session on its machine that says the address,
listed by it or not, rests parked, the node writes the park nowhere
either and answers it as put, saying no `surface`, since no line bears
who asked. A file of it would wait unread until something else woke the
session, and be read then against a clock that may have moved. A session
rests parked where all of this is so. By what the node last heard of it,
it has ended, in no host. As the node reads once the steer is judged, a
holder that runs would wake it, found as it is for a steer that wakes
(below); that holder's own record says its program is parked; no
`<id>.wake` stands for it; the node, having ended each turn its session
is done with, holds no turn for it, waiting or running; and no steer
waits unread in the inbox of any address it says or is listed by. A park
dated no later than the clock that was put in an inbox earlier is not
counted as waiting there; an address whose inbox can't be listed, or
whose name is no inbox's, counts as one where a steer waits. Where any
of that is not so, the park is put in its inbox as any steer is and
waits there, as it is for a session parked in a host, which its host
wakes, and as it is while the node's last reading of the presences
came up short or left one out, since one it missed may say the address.
This does not hold while a holder starts its program, whatever
started it, a wake, a key in its window or its own next try: until its
record says its program runs or the node holds its turn, a park judged
is written nowhere though its session is starting. Nor does it hold for
a session that has started outside its holder, or has newly said the
address, until the node hears of it: a park judged before then is
written nowhere though that session would have read it. A park a link
carried is written by the link's far end, which asks the node nothing. A
node from before this word writes each such park, and
no order of nodes is owed. A park
dated ahead wakes as any steer does, since it would
be read at a later start and park the session before it did what
woke it, and so does one whose `at` the node reads as no time, since
a reader may read one there. A node from before this word wakes for
every park, and no order of nodes is owed. An ended session whose
presence never said parked
counts too where a park marker of this boot names a running holder
whose own record says its program is parked, and is woken through it.
So is one whose presence said parked but names no such file, where a
park marker of this boot names a running holder, whatever its record
says. One live in a pi of its own is never woken through a marker.
A talk's file, `<ADDRESS>/replies/<id>.jsonl`,
is opened on the asking machine
first, and the lines its session writes are carried back to it, so a
talk reads the same wherever its session runs. Where it can't be opened
there, a steer for a session on that machine fails, saying so; one for a
session on another machine goes all the same, the log saying once it
is told that its talk didn't open: what it answers is kept there only
where that file stands all the same. A talk that opened here onto
what is no file that stands is said in the log too, wherever its
session runs.
An `act` of `wake`, alone, as the launcher's Wake asks, puts nothing in
the inbox, since the harness has no such act, and only wakes the session
there, so the launcher wakes one without starting a program to write its
file. A wake for a session on another machine, or where no holder's
file can be written, is refused, saying so. It is an error,
saying why, when no session goes by `address` now, as `no session goes
by SAK9FZ now`, when its machine is out of reach, when it runs on two
machines at once, or when the link can't carry it.

Only the person's own login speaks as the person. A steer whose `from`
names nobody, `joel` or `person`, in any case, is refused, saying so,
when the process asking runs as one of the machine's agents: on Linux,
in a unit of the person's service manager whose name begins
`agents.slice/pi-host-`, `agents.slice/mycelium-pi-` or
`agents.slice/mycelium-run-a-`, the last the scope that holds a run
an agent laid ([A Laid Run](the-socket/a-laid-run.md#a-laid-run)),
or in one under
`jobs.slice/` or `offload.slice/`; on Linux or a Mac, below a process
named `pi`, or below a Mac's pi host, the `node` its runtime keeps in a
folder named `pi-host`, as `/proc` or `ps` tells it. A Mac's kernel
keeps no control groups and gives a process whose starter ended to
launchd, so no `pi` stands above what a session left behind there.
It tells the job a process runs in: launchd starts a job's first
process, and whatever that process starts stays in the job. So on a
Mac the steer is refused as an agent's too where a pi host began
the asker's job, or a node did. An asker with this node among its
forebears is judged by those forebears alone. Where none of the
processes launchd started in the asker's job runs, what is left in
that job is refused: the person's own shell is among it once the
terminal program that started it has quit, and the refusal says so
and that a new terminal window is read as the person's own. A Mac
whose kernel tells no job of the node's own process judges by
forebears alone. Where it tells the node's job and none of the
asker's, the asker isn't read as the person's.
It is refused too
when the
kernel names no process at the client's end. On Linux it is refused
as well, and so is every ask that only the person's own login makes,
when the process runs in a service a command had the person's
service manager start, as a session starts for a run that must
outlive it: the first unit below that manager in the process's
control group, where it is a service that stands in the manager's
folder of such units (`systemd/transient` under the account's
runtime folder). The manager starts such a service itself, so no
`pi` stands above it. The refusal names the unit, its first forty
letters, and ends on what the asker can do. A scope a command
started, as a terminal's is, and a service the machine declares, as
a launcher's is, stay the person's; so does what such a service
asks that is not the person's alone, a run or a start among them.
This fences habit: a process of the account can write a unit its
manager reads as declared. Where the process can be
told and is the person's, the node says so to a link carrying the steer
to another machine; where it can't be read, the steer goes here but
crosses no link, since the far end refuses what claims the person
without that word, so it refuses all such steers from a node too old to
say it. On a Mac no asker can be read while `ps` is missing, ends
badly or runs past the five seconds it is given, which a loaded
machine can bring on and a process of the account can at will. Nor
can one `ps` doesn't list, one it lists with a forebear it doesn't
before any pi or pi host on its line, or one whose first 64
forebears, itself counted, hold no pi and no pi host and don't
reach the first process, which an agent can make of itself while
`ps` is in good health. So there an agent's steer marked as the
person's can reach a
session of that machine. It is kept as a habit there and not refused: a
refusal would cost the person their own words while `ps` is slow and
stop no agent set on it, since what an agent has launchd start
reads as the person's on a Mac. A `ps` the node never asked is no such
doubt and refuses the steer, saying to ask again: the node counts 64
`ps` asked and not yet done with and none gave its place back
inside the wait for one, or it could start no thread to read what
`ps` wrote. That is the node's own lack, which a process of the
account could otherwise bring on to gain leave, though it gains
the same still by ending `ps` badly, as above. It lasts until a
tool left ends or a thread can be started; a place counted for a
killed tool the node couldn't look at, or could start no thread to
wait for, stays counted until the node is started again. A steer from
anyone else, such as the node's own `machine`, goes as before. This
keeps an agent from speaking as the person by habit or mistake, not
one set on it, since a process of the person's account can move
itself into any unit of theirs, leave pi's line by forking twice, or
write an inbox itself.

`"Update"` asks `machine` to update itself to its configuration's main:
this one through its updater, and one a link of this node's reaches
directly through that link, which the far end takes only when its key
proved this machine asked. Any process of the node's account can ask
through its socket. The updater listens
on `/run/update-to-main/ask.sock`
(`/var/run/update-to-main.sock` on macOS), is asked the line `update`,
and answers a JSON line a step, each with its `step`: `fetching`,
`building` and `switching` while it runs, then one ending, `done`,
`unchanged`, `failed` or `refused`. The node logs each step and answers
the ending whole. A switch may restart the node or its link before the
ending comes back, and then the ask fails, saying so; the machine's
`updated` fact says how it ended.

`"CarryAsked"` asks that every session of `quest` standing on this
machine be carried together to `to`, a worker machine beside it, for
a program on
the machine that made this one, or on the machine whose node this
one names as its emptier: the unit `unit` on `from`, for the
reason `why`. This machine's own end of its link with that machine
says it (A Link, `Carry` said with `asked`), and the node believes
it as it believes `"Stays"` below: of an asker that hands on its
maker's word, and only where it reads `from` for itself as the
machine that made it, or where `from` is the machine its record
names under `emptied_by` (above) and it reads its maker for
itself. Any other asker is refused in words that name nothing it
chose, ``MACHINE carries a session for a program only on the word
of its maker or of an emptier its record names, and this asker
isn't believed to hand on either's word: ask on one of those
machines``, and nothing is read of the session. Of such
an asker the log says at most what the node read of the machine
it named, where the node takes the asker to hand on a link's word
and doesn't read that machine as the one that made it: once for
each reason it holds, of which it holds 256 before it forgets
them all.

While this machine's record names a node under `emptied_by`
(above), a carry so asked is taken from that node's machine
alone. One from any other machine, its maker among them, is
refused with no session read or told, ``MACHINE is being emptied
by OTHER's node, which alone moves its sessions until that ends:
ask again once MACHINE's own record names no emptier``, and the
log says
so once for each machine named. A machine that names none takes
its maker's, and an order taken back (below) is taken
from its maker whichever node is named, and from the node named,
since it moves nothing; a node the machine names no more takes
none back.
Which machine is named is read again once the carry has its
turn, so one asked as the name changes is refused as it then
reads. An emptier that is not this machine's maker gives no
machine a hypha: its asking is kept as no word that `to` was
given `quest`, and where the hypha goes on its session is
carried only to a machine the maker said was given it, ``MACHINE
carries ADDRESS at its emptier's asking only to a machine its
maker said was given QUEST, and "TO" isn't one: carry it to one
that is, or ask on its maker``. The session is told, and the
carry kept, naming the emptier's machine as `from`.

The unit's name is 128 bytes at most. The reason the session is told
and the carry kept by is `asked by UNIT on FROM: WHY`, held whole
to what a worker machine beside takes of a session's own arrival's
reason (A Link): 1024 bytes at most, with no control character, no line
or paragraph separator and no format character. A blank `why` or
`unit` is refused with one that doesn't hold, and the log says
nothing of either. Every session of the quest here is judged
first, with nothing written, and what refuses one refuses them
all, in the words of the first refused as the node lists them.
The node then refuses, with
no session told: while the person's stop of agents' starts
stands or can't be told; a quest of which no session stands
here; a session it holds in another quest; a machine
whose sessions run as its node's own account; a session in no hold
this node's own word names, or in one it doesn't say it started
looser than strict; a session told any carry from here, its own
among them, that its record of carries keeps as carrying still,
or as ordered by this run of the node, so a session has one carry on
its way whoever asks the next (one another run of the node
ordered, its session never gone, holds no asking back: a carry is
carried on from the memory of the node that told it, so the node
carries that one on no more, and the next asking tells the
session again; which run ordered one is read off its line's
`run`, not off the clock, and a line that says no `run`, or one
the node can't read as a whole number of 64 signed bits (a text,
a number written with a point or an exponent, whole or not, and
one past 64 signed bits that the node still reads as a number,
among them), is read by its time,
as another run's where it was ordered before this node began and
as this run's where since; a line whose `run` is a number past
what the node reads as any number is no line it can read, and is
passed over whole as a torn line is; two runs that began in the
same millisecond read as one; but a session
gathering that carry still, or one a
command told and waits on by itself, which outlives the node, may
then be told a second carry while the first is gathered); a `to`
that is this machine, the machine that made it or no machine's
name, none of which the record of what that machine gave
(`siblings/<machine>/<quest>/given`) keeps; a `to` that record
doesn't keep as given the quest where it keeps 32 machines as
given it, the most it keeps of one quest; a `to` whose mark there
can't be read or written, which the log alone says why; a quest a
person took
back from `to` on this machine and gave there by hand no more
since, or stopped sharing here, or of which that can't be told,
since a carry's share step would give it again; a `to` this
node counts as holding the most sessions it holds, or as having
fewer places than the quest has sessions here, each counted as
if the others stood there already; and, asked
last, a session that ran here again after three failed carries of an
agent's that began within the hour, until the minute its refusal
says, as an agent's own carry of such a session is refused.

Any other `to` that the record doesn't keep as given the quest is
kept there as given it, by this asking. The machine that made this
one asks a carry only to a machine it gave the quest (The Daemon
Interface, `carry` said with `why`), and what it says of every
machine it gave its quests comes at its link's own pace, which may
be a quarter of a second after its asking. The mark is the one
that word writes, the log
says `MACHINE keeps TO as given QUEST on the asking of the machine
that made it, which asks a carry there and hadn't said so here`,
and what that machine says next is kept whole over it, so a `to`
it doesn't name then is taken out. So kept, `to` reads as a worker
machine beside this one and is asked first whether it lets the
session's arrival, as any is: a `to` the record names for no quest
reads as none beside, which is why the word is kept and not only
believed.

A quest that ended on this machine, its README saying so, is given
to no machine by the machine that made this one, so of such a quest
the asking is no word of a gift and nothing is kept by it. Where
the record doesn't keep `to` as given the quest, the session is
carried on this machine's own word, as a session's own carry is
where that machine said nothing of `to` and the quest (The Worker
Socket): `to` is a worker machine this node hears beside it and
the quest is shown to be of this node's realm, or the carry is
refused in that carry's words with no session told, and `to` is
asked first whether it lets the arrival on this machine's word. The
log says `MACHINE carries ADDRESS to TO on its own word at a
program's asking: QUEST ended here, and the machine that made
MACHINE gives a hypha that ended to no machine`.

Otherwise the node tells each session an ordered carry by
`node@<machine>`, its own name, which a worker machine beside takes of
the one that asks it a session's arrival: never by the person, and
never by the unit, which is no cell's address and orders nothing.
`to` is asked of each first, and its yes to them all lets them
all. Each is then kept and told in the order the node lists them.
It keeps each carry so, in a line of its own, with the reason, the
fence it judges the
session to run in, never looser than the one it started the session's
hold in, and a word of its own, `askedBy`, `{"machine", "unit"}`,
then carries them on together as it carries on a
session's own carry: it waits for each session's done file, shares
the quest and asks each session's start of `to`, as an agent in the
agent fence, charged to the first of them. It answers
`{"Carried": {"step": "handed", "state": "done", "machine": TO,
"sessions": [], "handed": [ADDRESS, ...]}}` as soon as the sessions
are told, not once they have arrived. Its log says
`ADDRESS is told the carry of QUEST to TO that UNIT on FROM asks,
and this node carries it on`, of several `A, B are told` and
`carries them on together`, or `the carry of QUEST to TO that
UNIT on FROM asks isn't made: WHY`. Where a session can't be kept
or told once an earlier one was, those told end as they were
told, so the node carries them on, and answers an error that says
why and ends `; told by then, and carried on to TO: ADDRESSES;
told nothing, and still on MACHINE: ADDRESSES; ask the carry again
once those told have left, and it takes the rest`. Until then the
quest stands on both machines: its own trees stay with the
sessions still here, and go with the last of them. A session kept
and not told has that kept beside its line as a carry that failed
at `tell`, so the asking made again finds none of it on its way.
How the carry ended is told to
no orderer, the node's own name being no address: a failure is
kept beside its line, and the cell that line names as having
started the session is told of one that left it closed, as a carry
`ordered by MACHINE's node`. No run between two worker machines has
shown it end to end.

Said with `stands`, a whole number of seconds from 1 to 3600, the
order stands that long through a refusal. Each session's steer says
until when as `standsUntil`, a time in UTC to the millisecond
(`2026-12-17T07:42:00.000Z`), counted from the asking; the line kept
of each carry and the answer say the same time. A session that
refuses such an order keeps it and goes once nothing holds it
(Carrying a Quest), so the node carrying the sessions on reads no
refusal as the carry's end until ten minutes past that time, and
then only one of a session that wrote no done file since the order.
Meanwhile a carry so refused counts as on its way, so its session
is told no other. Only the node says `standsUntil`, and only of
such an asking: said in a steer by anyone else it is dropped.
A `stands` of 0 is refused, ``MACHINE lets an order stand a second
at least, and 0 is fewer: ask with `--stands 1` or more``, and one
past 3600, ``MACHINE lets an order stand an hour at most, and N
seconds is more: ask with `--stands 3600` or fewer``, with no
session told. A node from before this drops `stands`, and the
order it tells is spent by a refusal.
The orders that stand are held in memory: a node started again
waits on no carry an earlier run told, as of any carry
(RETRIES.md).

Said with `withdrawn` true, `"CarryAsked"` carries nothing: the
program takes back the order it asked of `quest` to `to`. It is
said with an empty `why`, believed as a carry is and judged by
nothing else. Each session of the quest running here, busy or idle,
is told `{"act": "ordered-carry-withdrawn", "to": TO, "by":
"node@MACHINE", "from": "node@MACHINE"}`, a steer put after the
order's that wakes no session: one parked or ended keeps no order
and is told nothing. Only once each was told is the order taken
back here. A refusal of it is then waited out two minutes more,
since a session that reads its inbox once a minute may take the
order up before it reads the steer. Past those it is waited out for
as long as the session's presence says its `carry` is `waiting` or
`carrying`, since one that took the order up leaves on it all the
same, and no longer than a refusal of an order that stands is.
After that a carry whose session refused ends as refused, and one
whose session left goes on. The node answers `{"Carried": {"step":
"withdrawn", "state": "done", "machine": TO, "sessions": [ADDRESS,
...]}}`, `sessions` empty where none of the quest runs here, and
its log says `the carry of QUEST to TO that UNIT on FROM asked is
taken back`, which sessions were told and how many orders of it
stood here. Where a session's inbox refuses the steer
the answer is an error that counts those told by then and ends `ask
the taking back again`, and the order stands here as it did. Said
with `stands` too it is refused, since
an order stands or is taken back. A node from before this drops
`withdrawn` and refuses the asking as a carry with a blank `why`,
with no session told, which is why it is said with an empty `why`.

A `"CarryAsked"` that says `starter` is refused whole, before
anything is read of its asker: ``MACHINE was asked a program's
carry that names a lane's starter, which is no program's, so
nothing was asked: that session's node asks it over its link, as
`CarryStart` ``. One that says it in any shape but a cell and a
hold within their bounds, `null` among them, is read as no ask.

`"CarryStart"` asks that every session of `quest` standing on this
machine be carried together to `to`, a machine beside it, for the
cell that started their lane: `starter` is `{"cell", "held"}`, that
cell's address and the hold the lane stands in here, `unit` the
hold the cell asks from, `from` its machine and `why` its reason.
Each of the six is said, `starter` whole and within its bounds
(A Link, `Carry` said with `starter`), and a key more refuses it,
`stands` and `withdrawn` among them: a starter orders nothing
that stands. This machine's own end of its link with `from` says
it, and the node takes it as it takes a starter's end (`End`
said as a starter's, above): of an asker that is a link's end,
where no person works. Any other is refused ``MACHINE takes a
starter's carry only where no person works, as from a link's
end, and a person works here, so this asker, judged BY, isn't
taken``. Which session asks is the asking machine's node's word,
as it is of every start that machine relays.

Whose lane it is the node reads of its own book and of nothing
the ask says. Under the lock carries are made under, every
session of `quest` standing here must stand in a hold the node's
own word of its presence names, which its book kept one of two
ways: as a start relayed from `from` whose line says that cell
asked it, the hold claimed by one session alone; or as the
arrival of a lane that cell began, asked from the machine this
node hears the cell stand on, as the end of such a lane is
judged (A Held Session). One of them must stand in the hold
`starter` names. One session that fails refuses them all, with
none told, in words that say the rule and nothing of which hold
failed, so an asker learns nothing of a hold that is another
cell's: ``MACHINE's book doesn't say the session asking on FROM
began the hold named and every other a session of that hypha
stands in here, so none was told: ask that session to carry
itself``. The log says which session failed and why. A hold
this node began the lane's session in again, after a boot or a
regrow, is neither kind, and is carried for no starter.

A starter's asking gives no machine a hypha, whichever machine
it is asked from: one asked from the machine that made this one,
or from the one it names as its emptier, is judged by these terms
alone and never as a program's of that machine. The lane lands
where the machine that made this one said the hypha was given, or
where this machine may carry it on its own word, which the
machine it goes to is asked of first, as of a program's carry
(above); nothing is kept as given by it. While this machine's
record names a node under `emptied_by`, only a cell on that
node's machine carries its lane, refused in the words a
program's is. What else refuses a program's carry refuses this
one, for all its sessions before any is told: the person's stop
of agents' starts, a session on its way, a hold whose fence
can't be read, and a landing the machine it goes to would refuse
or that is paced.

Each session is told `{"act": "ordered-carry", ...}` as a
program's carry tells it, with `why` saying who asked before
the cell's own words, `asked by its starter CELL on FROM: WHY`,
which whole must be one line of 1024 bytes at most that holds no
control or format character, and `unit` no more than 128 bytes:
``MACHINE takes a starter's carry only with the hold asked from,
128 bytes at most, and a reason that with its starter and machine
is one plain line of 1024 bytes at most, so none was told: say a
shorter reason``. The carry's kept line says
`"askedByStarter": {"machine", "cell"}` and no `askedBy`, so a
reader of it never takes a starter's carry for a program's. The
node's log says `ADDRESS is told the carry of QUEST to TO that
CELL asks as its starter from UNIT on FROM, and this node carries
it on`, or that the carry `isn't made:` and why. A node from before
this answers that it knows no such request, and no session is
told.

`"Unbegun"` asks whether the arrival of `session`, which a carry of
the machine `from` asked of this one, began no session here. The
node answers `"Noted"` only where each of its own readings says so.
No hold whose holder runs, parked ones among them, is the hold
`held` or names the session by its arrival or by pi's resume of it:
one that does may run it yet, whichever ask of its start began it.
No start that reopens the session is in hand: one handed to the
node holds its session as being reopened until it is answered, and
between the two no hold names the session yet.
Its record holds the session neither running nor parked to wake,
no presence here does, and no pi host here woke it. No start of it
waits its turn, as the turns stand once the node has looked at them:
a turn ends only as it is looked at, so one whose minute is up, or
whose session is done with it, is no start that waits. And no
session of that id was present here since the arrival's start in
`held` was asked, as its book of starts keeps that, by
the presences it keeps, its record of sessions and its record of
those that ended for good or left: one that ran here a while and
ended has its later work here. Each is read by when the session
last said anything here. What it last said before that start was
asked is of an earlier stay, which a session that left here and is
carried back had, and says nothing of this arrival. One that says
no time, or a time that doesn't read, is a no; and where the ask
names no hold, or the book keeps no start of it, so is any of the
three, whenever it was kept. Both times are read off this
machine's one clock. A KNOWN WRONG: where that clock was set back
between the start being asked and what the session it began next
says, that session reads as the earlier stay, the answer is yes,
and it could be started on both machines. Nor did this node carry
the session on from here, by its record of carries: since the
arrival's start in `held` was asked, as its book of starts keeps
that, and else within a day. A session that leaves for a carry is
let go as its hold ends and is kept among those that left only
once that carry is done, so between the two that record alone
says it ran here.
Anything else fails saying which,
`MACHINE can't say that arrival began no session: WHY`, and is no
yes; a node that can't read what it keeps says no. Of a hold that
is the arrival's or names the session, WHY is `the hold ID here,
running, is its arrival's or names it`, or `parked` for `running`
where its holder is parked, and of a start in hand `a start of it
is in hand here`; a carry still waiting to see its start
run reads a no that ends in the first as that the arrival still
runs, and waits on, and a yes as that its wait is over, and fails
then (Carrying a Quest). It answers only
the end of its link with `from`, by the proof a start that end
relays is counted beside that machine's alone by (frame 8): a
session's process can say a link's words at the socket, and what
stands here of another session is not its to read. An ask with no
`from` is refused, `MACHINE says whether an arrival began no session
only to the end of its link with the machine whose carry asked it`,
and any other asker, `MACHINE says whether an arrival began no
session only to the end of its link with the machine that asks, and
this asker isn't proved that end`: each one fixed line that names
nothing the asker chose. An ask that names a hold is answered of
it only where the node's own book of starts keeps that hold as an
arrival's start the machine `from` relayed here; of any other it
says `MACHINE says nothing of a hold its book keeps no arrival's
start of from the machine that asks`, whatever stands under that
id, so an end learns nothing of a hold it was never answered with.
The book keeps its newest 2048 starts, so a carry whose start it
has let go rests closed. An ask that names more than a link's end
hands on (frame 27) is refused in that end's words. The node's log
says what it answered of an arrival once in ten minutes for each
answer it gives, and then how many went unsaid since, the asking
machine and the session escaped.

`"RelayedEnded"` asks how the holds ended that starts relayed from
the machine `from` began on this one. A relayed start is counted by
the node that relayed it and begun by the node it went to, and only
the second is told how its hold ended, so only its book says a
program that left as it began. The node answers by that book, of
each hold on its own machine whose newest start `from` relayed.
`ended` holds those whose start says an end,
the newest start first and 64 at the most, each as `{"held",
"after_ms", "exit"?, "signal"?}`: the hold's id here, how long after
its holder held it the program left, and the code it left with or
the signal that ended it, as the book keeps them. `cut` is how many
more say an end and stand unsaid, left out where none does.
`unsettled` is how many say no end yet and are named by no session,
and `at` when the newest of those was asked, in milliseconds since
1970, left out where none is. A hold a session named counts as
neither: that session's own end tells of it. The answer is said
whole each time it is asked, the book keeping no word of what it
said before. It answers only the end of its link with `from`, by
the proof `"Unbegun"` is answered by: how another session's hold
ended is no session's to read. An ask with no `from` is refused,
`MACHINE says how the holds of relayed starts ended only to the end
of its link with the machine that relayed them`, and any other
asker in those words and `, and this asker isn't proved that end`:
each one fixed line that names nothing the asker chose. The node's
log says nothing of an ask.

`"EndedFrom"` tells a node how holds ended on the machine `from`,
`ended` being what that machine's node answered a `"RelayedEnded"`.
The node keeps each as it keeps the end of a hold of its own: on
the newest start its book holds of that hold on `from`, where that
start keeps no session and says no end yet, by one line of the
book's file. An end of a hold the book holds no start of is
dropped, and none is held for a start still landing: what a machine
says is said whole each time, so such an end is told again. It
answers `"Noted"` once each is kept or needed no keeping, and told
the same again changes nothing. A telling is refused whole,
`MACHINE takes no telling of how holds ended that is sent so: WHY`,
where `from` could be no machine's name, where it tells of more
than 64 holds, where it names no hold or one past 64 bytes, and
where a hold it tells of ended by both a code and a signal; nothing
is cut to fit. It is taken only from the end of this node's link
with `from`, by the same proof, and from any other asker refused,
`MACHINE is told how holds ended on a machine only by the end of
its link with that machine, and this asker isn't proved that end`:
a hold's end is its machine's to say. Where the book's file took no
line of an end, the start keeps it while the node runs and the
telling fails once, `MACHINE keeps how N of those holds ended only
while its node runs: its book's file took no line of them, and says
each when it is next written whole, so none need be told again`.
The node's log says nothing of a telling. A link carries both: the
end on the machine that began the holds asks `"RelayedEnded"` and
tells the other end, which gives its node `"EndedFrom"`
(`EndedHere`, frame 41). An end the node keeps in its own process
asks neither here: it reads and writes the node's book itself.
Three kinds of hold stay unsaid by the node that counted their
starts. One is a hold that ends once 64 the same machine relayed
later have ended, which no answer says. Another is every hold
relayed over a link whose other end is from before the frame. The
last is every hold relayed over a link the other machine dialled
to or from a machine whose sessions run as the node's own account,
where the node proves no asker the end of a link and so answers
and takes neither word.

`"Secret"` hands the node a secret's value the person released at
the machine that made this one, with the one command he approved for
it (frame 28). The node takes one only from the end of its link with
the machine that sends it, by the proof an ask after an arrival is
answered by (above), and only where its own record says that machine
made this one: a session's process can say a link's words at the
socket, and a worker machine beside is no place a person releases a
secret. An ask with no `from` is refused, `MACHINE takes a secret's
value only from the end of its link with the machine that made it`; an
asker not proved that end, in the same words and `, and this asker isn't
proved that end`; and the end of a link with any other machine,
`MACHINE takes a secret's value only from the machine that made it,
which the machine that sends this one isn't`, as is every value on
a machine that keeps no record of which made it. Then what it names
must be within its bounds, or it is refused `MACHINE takes no
secret's value sent so: WHY`: a session and a want of 1 to 128
bytes each; a variable's name of 1 to 128 letters, digits and `_`
that opens with no digit; a command of at least one word, the first
not empty, of 8192 bytes at the most, a byte counted for each word;
1 to 60 minutes; and a value of 1 byte to 64 KiB that holds no NUL.
Nothing is cut to fit. A node of this build has no place to run such
a command, so a value that passes each of these is refused, `MACHINE
has no place to run a secret's command`, nothing is run, and its log
says `FROM sent a secret's value for the session "SESSION" and its
want "WANT", and nothing is run: this node has no place to run a
secret's command`, each escaped. A line that names a secret's value
in its first 64 bytes and doesn't read as a request is answered `not
a request: a line that named a secret's value didn't read as one,
and is quoted nowhere`, never in the parser's own words, which may
quote it.

What holds a value says nothing of it: printed, it says `hidden`,
and no line a node or an end says holds it or its length. Each line
a value was read from or written as is overwritten once it is used:
the line a link's end read its frame from, the line that end wrote
its node, the line the node read, and the text its base64 was
written as. The value is overwritten as the last thing holding it
lets it go. What overwriting doesn't reach, and this program doesn't
bound: the kernel's buffers of the socket and the link, the SSH
process's own memory, the 8 KiB a buffered reader keeps beneath each
line it hands out, what the JSON reader copies as it reads a string,
a page written to swap, and a core dump. Root, the node's account
and an unfenced process of the sessions' account can read a command's
environment while it runs, which is where a value goes once a node
runs one.

`"Stays"` asks that the mark that keeps `machine` on the build it
runs be laid, or lifted where `lift` is `true`: the file
`links/mycelium.stays` beside its node's link, which has that machine
take no build a machine beside it passes on (below). It is a brake for
the machine that made the one it is laid on, and for nobody else. A node
asked for another machine asks it through the link reaching that
machine, and that machine judges the ask itself; any process of the
node's account can ask so, and the far end hands the ask on only where
this machine made it. A node asked for its own machine acts only where
the ask says `from`, the machine that asked, and the asker is
believed to hand on that machine's word as the one that made this
one: the test by which a run said `made` is taken as its maker's
(frame 15), with one thing more, that the node reads for itself
that its record names `from` as the machine that made it, where a
person works there too. So where no person works the asker is the
end of a link, which no session or fenced process there is, on a
machine whose sessions run as an account of their own. Which link
that end is, the node takes on the end's word, as it does for a
maker's start or run. An ask with no `from` for the node's own
machine is refused, `MACHINE lays and lifts its mark only at the
word of the machine that made it, which the end of its link with
that machine hands on: ask at that machine`, with the command to
say there as it is typed, `mycelium --realm REALM stays MACHINE`
and `--lift` after it for a lift, the realm the node's own, and a
machine named as no one plain word standing in it as `MACHINE`; a
`from` beside another machine's name is refused; and any other
asker is refused in words that name nothing it chose. The node
lays the mark as a new file that says which machine had it laid,
the command that asks it laid and the one that lifts it, each as
the refusal says it, in a folder it makes where none stands, and
syncs both; a
mark that stands already is left as it is, whoever laid it. It
lifts it by removing the file, and one that doesn't stand is lifted
as readily. Then it reads the mark as a build passed on would, and
answers `{"Stays": {"machine", "stands"?}}` only where what it read
is what was asked: the mark's own words where it was laid, and no
`stands` where it was lifted. Otherwise the ask fails, `its mark
couldn't be laid: WHY; WHAT STANDS` or the same of `lifted`, so an
asker is never told a machine is held that isn't. The node's log says
each ask, `stay asked of MACHINE: to lay its mark, by ASKER` or `to
lift its mark`, the asker as the kernel names it and as for a take,
and how it ended, `stay of MACHINE ended: WHAT STANDS, asked by
ASKER` or `ended with no mark read back: WHY, asked by ASKER`; the
end of a link that hands one on, or refuses it, says `OTHER asked
MACHINE to lay its mark`, with `, refused: WHY` where it did, an end
weighed as a worker among those refused. An ask that failed says
what is known of the mark. A node that couldn't be reached did
nothing, `its node couldn't be asked, so its mark is as it was`. One
that was asked and went before it answered, as a node restarting on
a build it took does, may have acted, `its node was asked and went
before it answered, so its mark may be laid or lifted or as it was:
ask again to read how it stands`; a machine that didn't answer in
time, or whose link dropped, may have acted too. `mycelium stays
MACHINE` asks it of this machine's node, and `--lift` lifts: it
prints the answer and ends 0 only where the node answered how the
mark stands, and otherwise prints nothing, says why on its standard
error and fails.

`"Stops"` asks that the record of a stop the person said be kept in
`machine`'s stops folder, `act` `{"keep": record}`, or dropped from
it, `{"drop": ID}`. A person stops their agents by a word said where
they work; the tool that hears it writes a record of each stop into
a folder that every session on that machine reads before it goes
on, and a made machine has a folder of its own. Until this ask the one
road for a record onto a made machine was a command run there as
the person's, and one whose launcher runs commands as another account
than its node's could begin none, so a stop said at home held no session
on any made machine. It is asked and judged as a brake is (`"Stays"`,
above), with three things of its own.

It is the person's to ask, and an unfenced agent's. A node asked for
another machine hands the ask to the link that reaches that machine
only where the asker is the person's own login, or an agent the
judge names short of strictly fenced that the second reading shows
unfenced, as a bearing is laid (`"LayBearing"`); any other is ended
`unasked`, `only the person or an unfenced agent has a stop's
record kept or dropped on a machine, and` why this asker is neither,
`this asks as a strictly fenced agent` or `the agent that asks isn't
shown unfenced, by each session claiming it and by the kernel`,
ending `; ask from a session begun outside every fence`, with
nothing handed on.

An agent lifts no stop the person laid. The node keeps whose word
kept each record it handed on, `person` or `agent`, then `stop
MACHINE ID`, a line each in `stopped-by-name.whose` in its state
folder; the person's word stands over an agent's, and a drop that
ended `dropped` takes the line away. An agent's drop of a record no
line says an agent's word kept is ended `unasked`, `HOME keeps no
agent's word as what kept that record on MACHINE, so it is held as
the person's, which no agent lifts; keep what you need under another
id`. An agent's keep under an id the person's word kept is ended
`unasked` too, since a copy can say the stop resumed: `HOME keeps
the person's word as what kept that record on MACHINE, and an agent
writes over no stop the person laid; keep it under another id`.

Known wrong: a record the person's word kept through a node that
kept no such line, or by a command run on the machine itself, has no
line, so an agent that names its id keeps a copy over it.

It dials nothing and is asked once. Whatever else is asked of a
machine dials it where its link rests, and waits for a link that
dropped; a stop goes to the link that is up as it is asked, or ends
`unreached`, `no link reaches MACHINE now`. A machine whose link the
node lets rest has nothing on it for a stop to hold, a stop said
for every machine would dial every one at rest at once, and whatever
asked holds the stop and asks again ([RETRIES.md](../RETRIES.md), 12).
A worker machine that links after a stop was said is told of it at that
asker's next look, and holds nothing until then.

And every way it ends is told apart, since what asks acts on which
it was. `ended` is one of nine, each a word that `mycelium stops`
prints alone on its standard output, ending with a status of its
own, why on one line of its standard error, `mycelium: WORD: WHY`:

| `ended` | Status | What it says |
|---------|--------|--------------|
| `kept` | 0 | the record stands in the machine's folder, renamed into place and the folder synced |
| `dropped` | 0 | no record of that id stands in the machine's folder |
| `unreached` | 69 | the ask reached this machine's node and was put nowhere that could act on it: no link reaches the machine now, the link dropped as the ask was put to it, or the machine's end couldn't reach its node. The record is as it was |
| `unknown` | 75 | the ask was put to the machine's link, or to a node, and went unanswered: the link dropped before it answered, the machine didn't answer in time, a node was asked and went, or the machine answered what is no ending of the ask. The record may be kept or dropped or as it was. It is said too where the machine did what was asked and couldn't sync its folder after: the record is in place, or taken away, and may not stand so after a power cut. Either way the ask is safe made again: a record kept twice is the same bytes, and one dropped twice is as gone |
| `refused` | 65 | the ask reached the machine it names and was judged there and not done, for what asking again wouldn't mend: the record is none a machine keeps, the record of its id there was sent later, the folder is full of stops that stand, the record couldn't be written or taken away, or a link's end named another machine than its own. That machine answered, so it is in reach, and the record of that id there is as it was |
| `unasked` | 64 | the ask was refused on the asker's own machine before any link was tried, by the command or by that machine's node: the record is none a machine keeps, the asker isn't the person, or the node there takes no such ask from it. It says nothing of whether the machine is in reach, and asked again the same way it ends the same |
| `not-its-maker` | 77 | the machine asked takes the asking machine's word as no maker's of its own: its link's key isn't proved or was pinned by no hand, or its record names no maker or another |
| `no-folder` | 78 | the machine's node keeps no stops folder (below) |
| `too-old` | 76 | a node on the way, or either end of the machine's link, is from before this ask, and why opens with whose: `this machine's node is from before the ask (`what it said`)`, `MACHINE's link here is too old to carry a stop's record`, `MACHINE's mycelium is too old to keep or drop a stop's record`, or `MACHINE's node is from before the ask (`what it said`)` |

Where this machine's own node can't be asked the command says none
of these: it prints no word and fails as every command of the client
does, `mycelium: this machine's node couldn't be asked: WHY`, and
status 1. That node is back in seconds, where a machine no link reaches
may be hours, so what asks asks again at its next look and backs off
for `unreached` alone. A client from before the ask ends 64 too, its
status for words it can't read, and prints no word: like `unasked`
it asked nothing of the machine. On 77, 78, 76 and 64 nothing on
this road will keep the record however often it is asked, so what
asks falls back to the road it had before, a command run on that machine
as the person's; on 69 and 75 it asks again, and on 65 it says why
and asks no more.

The record is typed: `id`, and any of `shadow`, a boolean,
`said_by`, `where`, words or `{"link"?, "thread"?}`, `words`,
`reaches`, a list of words, `resumed`, `{"at"?, "by"?}` with `at` in
milliseconds since 1970, and `sent`, a whole number of milliseconds
since 1970 by the clock of whatever asks, as it sent this copy
(below). Each but `id` may be left out or null, and is then left out
of the file. Any other field is refused by its name, never dropped,
since one dropped unseen could be the one that narrows a stop or
lifts it: `a room keeps no field NAME of a stop: it keeps id,
shadow, said_by, where, words, reaches, resumed and sent`. The `id`
is the file's name with `.json` after it, so it is 1 to 200 letters,
digits, `.` and `-`, the first of them no `.`: one name in one
folder, which holds no slash and is neither `..` nor a name the node
stages a record under. An id that isn't is refused unread by each
node it reaches, and no log says it. The node makes the file's name
and its bytes from those fields, so nothing an asker words is a path
or a line of the file, and adds `carried_from`, the machine that had
it kept. Two bounds hold, each for what it gives. A record is at
most 32768 bytes as it crosses, this record as one line of JSON: it
crosses as one line of a link every other ask of its machine shares,
and each session on the machine reads every record its folder holds
before it goes on. And a folder that holds 256 records or more,
every `.json` there counted, the resumed with the standing, grows no
further by the resumed: a keep of an id not there makes room for
itself, the node taking away the record that says `resumed` and was
sent longest ago, one that says no `sent` first, and saying which in
its log, `stop asked of MACHINE: its folder held 256 records, so ID,
the resumed one sent longest ago, was taken away to make room for
ID`. What asks resumes a stop by keeping its record again, so
without it the folder, which is on the machine's one disk and read
whole by each session, would grow with every stop ever said. A
record kept in the place of one of its id counts nothing, and one
dropped makes room. Where no record there says `resumed` none is
taken away, and the new one is kept beside them: a stop the person
said holds however many stand. It is `refused` only at 4096 records
with none resumed, `its stops folder holds N records, none of them
resumed, and keeps 4096 at most: a record dropped there makes room`,
which is the one guard of the machine's disk, 128 MiB at a record's
most.

The copies of a record end as they were sent, in whatever order
they land. An id stands again after it was resumed, in a copy that
may be the first one's very words, and an ask that ended `unknown`
may land after one sent since, over another link or the same: the
machine's end hands each ask to its node apart, and nothing recalls
one. So what asks says in each copy when it sent it, `sent`, and the
node writes no copy over one of its id whose `sent` is later: that
keep is `refused`, `the record of that id there was sent at N, later
than this one's M, so it stands as it is`, and the file is as it
was. One sent at the same time or after is written, and so is one
over a record that says no `sent` or that can't be read as a
record. A copy that says no `sent` asks no order and is written
whatever stands, as one a hand keeps. So a stop is resumed on a
machine by keeping its record again with `resumed` in it, and never by
a drop: a drop takes the record away whenever it was sent and
forgets the order with it, so a keep sent before it that lands
after it is kept. A drop is for the person's hand: what asks ends a
stop as it resumes one, by keeping its record again with `resumed`
in it and a later `sent`.

A node asked for its own machine acts only where the ask says
`from` and the asker is believed to hand on that machine's word as
the one that made this one, by a brake's test; any other asker is
ended `not-its-maker`, an ask with no `from` told the command to
say at the machine that made it, `mycelium stops keep MACHINE
RECORD` or `mycelium stops drop MACHINE ID`. A `from` beside another
machine's name is `refused`. It keeps a record by writing it as
one line under a name of its own in the folder, mode 0644, syncing
it, renaming it into place and syncing the folder, and answers
`kept` only after: no session reads half a record, and one said
kept stands after a power cut. Where the folder couldn't be synced
once the record was in place, or once one was taken away, it
answers `unknown` and never `refused`: what was asked is done, and
read by every session there, so a refusal always says the record of
that id is as it was. It opens the folder and each name in
it through no link, so a link laid in the place of a record is
written through to nothing, and one dropped is taken away itself,
never what it names. It drops the record of an id whoever laid it:
a record a command run on the machine as the person's wrote, on a
machine whose node came to keep the folder since, is ended by this road
as one it kept is, and a keep writes over the record of an id whoever
laid it all the same. One that isn't there is `dropped` already.
The node holds nothing of a stop besides the file: it keeps no list
of what it was asked, asks nothing again, and lifts nothing by
itself. The folder is synced, though a folder's sync empties each
file renamed into it unsynced since the file system's last commit:
this one is the node's account's alone to write, each record is
synced before its rename, and a record dropped leaves no file to
sync in its place.

The folder is the one the node was told of as it started, `mycelium
node --stops DIR`, named whole from the root or the node refuses to
start. A build from before the flag refuses it, so a unit names the
folder as `MYCELIUM_STOPS` in the node's environment instead, which
such a build reads past; a node given it there starts itself again
with it as the flag and without the variable, as with a queue's
record above, and a name not whole from the root there is said in
its log and left out. A node told of none keeps records in
`pineapple/stops` in its state home, the folder `XDG_STATE_HOME`
names or `.local/state` under its home, only where that stands as a
folder already, a link to one followed: it is for machines made before
their unit named the folder, whose image lays such a link to the
folder their sessions read, and goes once no machine from before the
word stands. The node never makes a stops folder, since one it made
is one no session reads, and a record kept there would be said
`kept` and hold nobody. Where it was told of none and none stands,
it ends each ask `no-folder`, to the machine that made it alone.

The record's `words` are the person's, and on a made machine every
session's model may read the folder, so what is kept there is what the
person is willing for every session on that machine to read; the node's
log holds none of them. It says each ask, `stop asked of MACHINE: to
keep ID, N bytes, by ASKER`, or `to drop ID`, the asker as the
kernel names it and as for a take, with `for MACHINE` after it
where an end handed it on; how it ended, `stop of MACHINE ended: ID
WORD, asked by ASKER`, with `: WHY` after the word where it wasn't
done; and an ask whose id names no file, `stop asked of MACHINE is
refused unread: WHY, by ASKER`. The machine whose folder it is says
of a drop it did which it was, `dropped, its record taken away` or
`dropped, none stood there`: the answer is `dropped` for both, and
only the first ended a stop some session there read. The machine
that asked it of another hears the answer alone, and its log says
`dropped`.

`mycelium stops keep MACHINE RECORD` asks it of this machine's
node, `RECORD` being the JSON object itself or `-` to read it from
the input, of which it reads no more than twice the most a machine
keeps; `mycelium stops drop MACHINE ID` drops one. What no machine
keeps it refuses itself, in the words a machine's node would, before
any node is asked.

`"StartsOf"` asks that the starts agents ask of `machine`'s node be
stopped, `act` `"stop"`, let again, `"resume"`, or only said,
`"list"`. The person stops agents' starts by a word their own login
says to the node of the machine they work at (`"Starts"`, above),
and a made machine has no such login. It is a request of its own and
no field of `"Starts"`: a
node from before a field reads past it, and would stop its own
starts for an ask that named another machine's. It is asked and
judged as a stop's record is (`"Stops"`, above).

It is the person's to ask, and an unfenced agent's, a list too,
since a list names the folders of the sessions begun there. A node
asked for another machine hands the ask to the link that reaches
that machine only where the asker is the person's own login or an
agent shown unfenced, as a stop's record is asked; any other is
ended `unasked`, `only the person or an unfenced agent has a
machine's starts stopped, resumed or listed, and` why this asker is
neither, as above, with nothing handed on.

An agent lifts no stop the person laid. The node keeps whose word
stopped a machine's starts by name, `person` or `agent`, then
`starts MACHINE`, a line in `stopped-by-name.whose`; the person's
word stands over an agent's, and a resume by name that let them go
takes the line away. An agent's `stop` asks the machine a `list`
first, and where its starts are stopped already the stop is handed
on and kept as no agent's word: whoever stopped them resumes them.
Where that `list` ends otherwise, no stop is handed on and the ask
ends as the list did.
An agent's `resume` is handed on only where a line says an agent's
word stopped them, and else ended `unasked`, `HOME keeps no agent's
word as what stopped MACHINE's starts by name, so the stop is held
as the person's, which no agent lifts; list them to see how they
stand`. While the person's stop said at that node
stands, no agent's `resume` by name is handed on: `HOME's stop of
agents' starts, which the person said, stands and reaches MACHINE,
and an agent lifts no stop the person laid; ask again once it is
resumed`. Nothing resumes a machine's starts but the word of whoever
asks it.

A session on a worker machine has no node's socket of its own
account, and that machine's node starts every session in a fence, so
none there is shown unfenced. It asks at its node's worker socket ([The
Worker Socket](the-socket/the-worker-socket.md#the-worker-socket)), and
that node asks the machine that made it, for a hold it says it
started looser than strict. That machine's end of the link hands the
ask to its node with the worker's name as `from`, for a worker it
dialled and for no other end ([A Link](a-link.md#a-link)). A node
handed an ask that names another machine than its own and says a
`from` takes it as an agent's, held to all above that an agent's ask
is, only where its asker is proved the end of a link, as the asker
of a session's entries for another machine is. Any other is ended
`refused`, `HERE takes a worker machine's ask of another machine's
starts only from the end of its link with that worker, and this
asker isn't proved that end; ask from a session on the worker
machine`. Where `from` is the machine that made this one, the ask is
ended `refused` too: `a link's end asks of its own machine's starts
alone, and this names another than HERE`.

It dials nothing and is asked once: it goes to the link that is up
as it is asked, or ends `unreached`, `no link reaches MACHINE now`.
A machine whose link the node lets rest runs no agent to start
anything, and a machine that links after a stop was said by name is
stopped only when it is asked again.

The stop the person says of the machine they work at (`"Starts"`)
reaches the machines it made by this ask, with nobody asking each by
name. Once the node there has stopped its own starts it begins to ask
each machine a link there reaches, and answers the person, how
its own starts stand and no more, waiting on none of them. Each is
asked a `list` first, and a `stop` where
the machine says its starts are allowed. A machine that says they are
stopped already was stopped by another word, as the person's by
name, and is left to it. A machine that links while the stop stands
is asked the same as its link takes the node's asks, and a link
is asked once for each stop: one that answered how the machine
stands, or that it takes no such ask from there, is asked no
second time, and one that went unanswered is asked again as the
machine next links or at the person's next `stop` or `resume` there,
never by time. The node keeps which machines it stopped in
`starts.stopped.rooms` beside `starts.stopped`: `stop` while the
person's stop said there stands, then `ours MACHINE` for each machine
it stopped and `theirs MACHINE` for each the person said a `stop`
or a `resume` of by name while it stood. At the person's `resume`
there the node asks each `ours` machine to `resume` and lets it go
where it says its starts are allowed; one no link reaches then is
asked as it next links. A `theirs` machine is asked nothing by that
stop or its resume, so a machine the person resumed by name stays
resumed when it links again, and one they stopped by name stays
stopped; a word said by name once no stop stands there takes a
machine out of those owed a resume. A stop a machine's node took from
the machine that made it goes no further: that machine asks each
one itself. Each ending is said in the node's log, `starts
of MACHINE stopped with HOME's, which the person stopped`, `starts
of MACHINE resumed with HOME's, which stopped them`, and where a
machine isn't known stopped, `so agents there may start sessions
still`, with how its ask ended. A word said of a machine by name
is said with whose it was, the person's or an unfenced agent's.

A node reads that record from
`starts.stopped.machines` where that file stands and from
`starts.stopped.rooms` where it doesn't, writes
`starts.stopped.rooms` alone, and takes the other away as it
writes: so a node from before, started again on the same state
folder, reads what this one kept. A later build keeps it as
`starts.stopped.machines`. A `starts.stopped.machines` that can't
be read is read as no record, whatever the other file holds, and
the log names it and says why once; one that can't be taken away
is said in the log at each write, and is what a node started again
there reads.

The person's answer (`"Starts"`) names each machine the stop has
to do with, as `rooms`: a list of `{"machine", "stands",
"ended"?}` in the order of the machines' names, left out where it
would be empty. So a node told no stop answers letter for letter
as one from before this, which named none, and a
reader from before this drops it unread. While the stop stands it
names each machine a link there reaches, each it asked under that
stop, in reach still or not, each machine the node made that its
book holds standing, linked yet or not, and each machine a word is
kept of; once the person has resumed, each machine still owed that
resume and no other. `stands` is one of six words today:

| `stands` | What it says | May agents there start sessions still |
|----------|--------------|----------------------------------------|
| `stopped` | the machine said its starts are stopped, with the node's own, by the stop said there: its resume lets them go | no, by what it last said |
| `left` | the machine said its starts stood stopped already, by another word, and they are left to it: the resume said there leaves them stopped | no, by what it last said |
| `by-name` | the person said a `stop` or a `resume` of the machine by name while the stop stood, and neither the stop nor its resume asks it more | as that word left them, which `mycelium starts list MACHINE` says |
| `asking` | the machine is asked and hasn't answered, or is about to be asked | yes, until it answers |
| `untold` | the machine's starts aren't known stopped: the last ask put to it ended as `ended` says, and it is asked again as it next links or at the person's next word there | yes |
| `stopped-still` | no stop stands at the node, and the machine is stopped by that stop still: the resume hasn't reached it, or its ask ended as `ended` says | no: they stay stopped until it next links or the person resumes them by name |

`ended` is there only where the last ask put to the machine ended
without its saying what was hoped of it, and is that ending's
word alone, from the table below: `unreached`, `unknown`,
`refused`, `unasked`, `not-its-maker` or `too-old`; `allowed`,
where a machine answered the `stop` that its starts are allowed
still; or `stopped`, where one answered the `resume` that they
are stopped still. The why a machine gave stays in the node's
log and rides no answer. These are the whole set today, and a
later node may say another: a reader shows a word it doesn't know
as it was given, fails no answer for one, and counts a machine as
one where agents may start sessions still wherever `stands` is
`untold`, `asking` or a word it doesn't know, and wherever it is
`by-name` and the word the person said of the machine by name was a
`resume`, which this answer doesn't say and `mycelium starts list
MACHINE` does.

Every machine reads `asking` in the answer to the `stop` itself,
which waits on none; `mycelium starts list` says how each ask
ended. How an ask fared is kept in memory alone. So after the
node starts again each machine a link reaches reads `asking`
until it has answered, though nothing is put to its link before
the link takes the node's asks; and a machine the node before kept
as asked to stop, which no link reaches now, reads `untold` with
`unreached`. So does a machine the node made that no link has reached
since the stop was said: it is asked nothing until it links, and
is named from the node's book of its makes. A machine that answered
and has gone out of reach since reads by that answer still,
however old: `stopped` and `left` are what the machine last said,
asked once while its link holds. A machine that takes no such
word from this one, as
another of the person's own machines, reads `untold` with
`not-its-maker`: the stop said here doesn't stop its starts, and
the answer says so.

The machines the node made are read from its book of makes, a
file, as the person asks, while the stop stands; and once it is
resumed, while a machine is still owed that resume, for the machines
gone for good alone, below. Where
the names may be fewer than the machines made, the answer says so
beside `rooms`, as `rooms_short`: one word, left out where the
book read whole and always where no stop stands, so a reader from
before it drops it unread. It is one of three words today:

| `rooms_short` | What it says |
|---------------|--------------|
| `book-slow` | the book wasn't read in the two seconds the answer is held for it, or a read begun at an earlier answer is out still: of the machines made there that no link reaches, those the last read that read the book named are named |
| `book-unread` | the book couldn't be read: the same are named |
| `book-torn` | a line of the book was passed over, as one cut short by a crash, so a make it kept may be hidden: each make the book could say is named |

The answer says both under later names too:
the list as `machines` and the word beside it as `machines_short`,
each letter for letter what `rooms` and `rooms_short` say, and
left out where they are. A reader takes the later of each where an
answer holds it and the earlier where it doesn't, so an answer
from a node of either side of that day reads the same. The earlier
pair is said until every reader reads the later; a later build
says the later alone.

The answer is never held longer than those two seconds for the
book: the person's stop is done before the book is read, and a
read past its time is left to end by itself. One read is out at a
time, so while one is out each answer says `book-slow` at once
and begins none beside it. Nothing reads the book again by time,
only at the person's next ask. A read that hasn't ended is said
ahead of what it would have found, so `book-slow` may stand for a
book that is unreadable or torn too; a read that ended found the
book unread or torn, never both. The node keeps, in memory alone,
the machines its last read that read the book named, a read that
ended past its time or passed over a torn line among them, and
names those where the book isn't read as the answer is made: none
where it has read none since it started, one released since among
them still, and one made since not. The why stays in the node's
log, said once a cause and again once the book has read whole
between. A later node may say another word: a reader shows it as
it was given and fails no answer for one. A make kept before makes
named their realm is named with the realm's own.

A machine the book holds released, with none made under its name
since and none a line passed over may have made, is gone for
good: it links no more, so nothing can ask it to stop or to start
again. What the node keeps of one that no link reaches is let go
as the person asks: it is struck from the record of the stop, the
log says so once, and `rooms` names it no more, under the stop or
after the resume. One a link reaches still, as where its release failed,
is named as it answered until that link is gone. Where the book
isn't read as the answer is made nothing is let go: under the
stop `rooms_short` says so, and after the resume the machine reads
`stopped-still` until a read reads the book, which the log says
nothing of.

Known wrong: the `list` and the `stop` are two asks, so a machine
stopped by name between them is kept as stopped by the node; one
this machine made that no link has reached since the stop was said
is named nowhere where `rooms_short` says `book-unread` or
`book-slow` and no read since the node started named it, and may
be hidden where it says `book-torn`: the word says the names may
be too few, and names no machine; a machine
the book holds released that lives on all the same, and links
again after the node let go what it kept of it, is asked as one
never reached, so starts it holds stopped by this node's stop
read `left` under the stop and the node's resume leaves them
stopped, and with no stop standing it is asked nothing: they stay
stopped until the person resumes them by name; nothing but
`mycelium starts` reads `rooms` yet, so whatever shows the person
their stop from `stopped` alone says nothing of a machine it hasn't
reached; and a stop that stood before a node took this build
reaches the machines it made only once it is said again.

The node of the machine named does it only at the word of the
machine that made it, which the end of its link with that machine
hands it as `from` (frame 32) and the node judges again, as for a
brake. Asked at its own socket with no `from`, or by any other
machine, it ends `not-its-maker` and changes nothing: on the
person's own machine their own login stops starts by `"Starts"`,
and this road is none around it. An ask a link's end hands on that
names another machine than its own ends `refused`. What it stops is
what `"Starts"` stops, the same mark in the node's state folder, so
it holds through a restart till resumed, by this ask or by a login
of the person's on that machine.

Every way it ends is told apart. `ended` is one of eight, each a
word that `mycelium starts ACT MACHINE` prints alone on the first
line of its standard output, ending with a status of its own, why
on one line of its standard error, `mycelium: WORD: WHY`:

| `ended` | Status | What it says |
|---------|--------|--------------|
| `stopped` | 0 | the machine's node refuses every agent's start, after what was asked: stopped by this ask or before it. `newest` is the sessions its node started lately, newest last, which the command prints a line each after the word |
| `allowed` | 0 | the machine's node lets agents start sessions within their limits, after what was asked, with `newest` as above |
| `unreached` | 69 | the ask was put nowhere that could act on it: no link reaches the machine now, the link dropped as the ask was put to it, or the machine's end couldn't reach its node. Its starts are as they were |
| `unknown` | 75 | the ask was put to the machine's link, or to a node, and went unanswered, or was answered by what is no ending of it. Its starts may be stopped or allowed or as they were, and the ask is safe made again: starts stopped twice are stopped, and a list changes nothing |
| `refused` | 65 | the ask reached the machine it names and was judged there and not done, for what asking again wouldn't mend: its mark couldn't be written or taken away, or a link's end named another machine than its own. That machine answered, so it is in reach |
| `unasked` | 64 | the ask was refused on the asker's own machine before any link was tried: the asker isn't the person, or the node there takes no such ask from it. It says nothing of whether the machine is in reach |
| `not-its-maker` | 77 | the machine asked takes the asking machine's word as no maker's of its own: its link's key isn't proved or was pinned by no hand, or its record names no maker or another |
| `too-old` | 76 | a node on the way, or either end of the machine's link, is from before this ask, and why opens with whose: `this machine's node is from before the ask (`what it said`)`, `MACHINE's link here is too old to carry an ask of a room's starts`, `MACHINE's mycelium is too old to stop, resume or list a room's starts`, or `MACHINE's node is from before the ask (`what it said`)` |

Where this machine's own node can't be asked the command says none
of these: it prints no word and fails as every command of the client
does, status 1. Each node says the ask in its log, `starts asked of
MACHINE: to ACT, by ASKER`, the asker as the kernel names it with
`for MACHINE` after it where an end handed it on, and how it ended,
`starts of MACHINE ended: WORD, asked by ASKER`, with `: WHY` after
the word where the machine didn't say how its starts stand.

`"Take"` asks `machine` to take a build it is not remade for: `kind`
is `mycelium`, the node itself, `harness`, what its sessions start
with, or `pi`, the pi they start, and `path` is the build's store
path. Beside those it names only whether the build goes onward and
to which machines, as `to`, or `onward`
with `to_all` (below): no key, no cache and no command. This machine
takes it itself,
and one a
link of this node's reaches directly is asked through that link, from
whichever end of it this node is, and the far end takes it only when
something proved this machine asked. Any process of the node's account
can
ask through its socket, so each node says in its log who did: a line as
it is asked and a line as the take ends, with the machine, the kind, the
path, and the asker's process, account and control group as the kernel
says them; the line as it is asked says too that the take is to go
onward, and to which machines, where it asked that. A link's end handing
a take to its node
adds
`from`, the machine whose node asked, which is logged with it and
decides nothing; a client asking for itself leaves it out. The end adds
`passed` too, as `true`, where it heard any end but the machine that
made this one say its node proved the build and passes it on, or name
this machine among the machines the build goes onward to. Beside it the
end says what it knows of whether a machine beside this one vouched for
the build, as `vouched`: `true` where it holds the asker as a machine
beside this one and heard it say the first; `false` where the take said
no such thing and only names this machine; and nothing where it can't
tell, the asker having said the first while the end held it as no
machine beside this one, as one heard ahead of its facts is. An end
from before the word says nothing either. The node holds every take
told as `passed` alike and keeps what the end said of it (`passed_on`,
below); `vouched` without `passed` says nothing. The word is believed
of whoever says it at this socket, as `passed` is: either only has less
taken, yet a process that reaches the socket can have the node keep
that a machine beside it vouched for a take none did, and `passed_on`
says no more than that. Of a take of this machine `passed`
has the node keep its own build where the one passed is another of its
revision, and answer `on trial` where it is the build on trial, so
whoever says it has only less taken; of a take of another machine the
node passes over it, so no process at a socket has a node say `passed`
for it. A build passed on by a machine this node keeps as a worker of
its own is refused, `FROM is a worker of HERE's own, and HERE takes a
build passed on only from a room beside it`: the key such a worker's
link came in by may be one a machine beside this one holds too, and what
a worker proved is its maker's to ask of it, never the worker's to have
its maker run. The node keeps a machine as a worker of its own only once
its own dial of it is let in, since the node started, so until then this
refusal holds nothing: a build such a worker passes on in that time is
taken as one from a machine beside it is, held to this node's own key
and floor and proved by its own health as every build is. That time is
the worker's to stretch: the mark is laid by this node's dial of it,
which a worker can leave unanswered while it dials in itself. So the
refusal holds a worker's stale link, and not a worker that means to pass
a build, which this node's key, floor and health alone hold.

A `path` is taken only where it is spelled as a store path is: a
folder and, below it, one name, which is 32 letters of nix's hash, a
dash, and a name of letters, digits and `+ - . _ ? =`, the folder's
own names being of those letters and none of them such a name. One
spelled any other way is refused by
the node asked, before any link is, and
again by the far end of a link, before it says or asks anything: so a
path names no file below a build, holds nothing nix reads more into,
as it reads an output to build into `.drv!out`, and holds no words
the machine that dialled the link would read, in the far end's log, as
its key being turned away. That log says a take with the path only
where it is so spelled, and a refusal in words of its own. The machine
taking it refuses, too, a path that is no entry of its own store,
`/nix/store`, and each of the three one that names a derivation
(`.drv`), which nix would build, before anything runs. It fetches the
path from
the cache its nix already substitutes from (`nix-store --realise`),
then has nix check that the path and all it needs carry a signature
of a key its own configuration trusts (`nix store verify
--sigs-needed 1 --recursive`). One thing is let by: a path it needs
that the machine's running system already holds is asked no
signature. A machine made from an image holds the image's own paths
unsigned, and what its system runs already, as root, a build that
needs it trusts nothing new by. What the system holds is what nix
says `/run/current-system` needs (`nix-store --query --requisites`),
each a whole store path, and nothing else: no profile and no other
link, and a path merely in the store is no such path, since a
session can build one there. The node then asks nix of the build and
of each path it needs beyond those, by name (`nix store verify
--sigs-needed 1 PATH...`); the build itself is asked whatever holds
it. Where nix can't say what the system needs, says nothing, or says
a word that is no entry of the store spelled as one is, of it or of
the build, nothing is let by and the first check runs whole. So too
where a path left to ask by name is a derivation, which nix may read
as what it builds, or where the system's link names another system
once nix has answered than it did before. No command names more than
1,000 paths: more are asked in further commands, the build named in
each. The node's log says each time how many of the paths the build
needs were the running system's own, and the store path its link
named then, or why nothing was let by, so a take refused for want of
a signature tells whether this was tried. Nix alone judges a
signature; the node reads none. Where either fails the take is
refused
in nix's last words, and nothing is changed. Those words cross to
whoever asked with no address's account or the values after its `?`
in them, as do the words of a unit that refuses. Nix asks no signature
of a content-addressed path, which anyone who can add to the store can
make, so the build itself is refused where nix describes it as one
(`nix path-info --json`), or describes it in no way that says; what
it needs may be one, since the build's signature names each. One take
runs at a time, and a second waits its turn.

A `harness` is taken by the harness's own unit, since its profile is
root's. The node writes the path, one space and the hash of the
path's contents that nix's record holds (its `narHash`, which the
signature nix checked is over), one line, as the file `node-harness`
in `/var/lib/node-harness/ask`, beside it under a name starting with
a dot and then moved into place. Where nix describes that hash as
anything but one word opening `sha256-`, no ask is written and the
take is refused. The unit takes the ask away as it reads it, checks
the path again, taking it only where its own hash of what is there
(`nix hash path --sri`) is the one the ask names, so root takes what
was signed, and says how it ended, one line, as
the file `node-harness` in `/var/lib/node-harness/said`, written
beside it and moved into place: `took PATH`, or `refused PATH:
REASON`. The node waits on what the unit does, which watches of those
folders tell it, and never on how long the unit takes. An ask still
there after a minute was read by nothing: the node refuses, saying
so, and takes the ask away. An ask gone was read, and the node
answers once a file that wasn't there before the ask says `took` of
the path, or refuses with the unit's reason; only fifteen minutes
with nothing said ends that wait. Where the unit says nothing
anywhere, having no such folder, the node answers once the profile
`/nix/var/nix/profiles/node-harness` resolves to the path, and
refuses after the minute otherwise, saying whether the ask was read.
A session started after takes the new harness, and those running
keep theirs.

A `pi`, the pi a session on the machine starts over the one its image
holds, is taken as a harness is, by the same unit, each of its files
named `node-pi` where a harness's is named `node-harness`: the ask in
`/var/lib/node-harness/ask`, the unit's word in
`/var/lib/node-harness/said`, and the profile
`/nix/var/nix/profiles/node-pi`, checked as a harness is and waited
on alike. A session started after takes the new pi, those running keep
theirs, and the node doesn't restart. Like a harness, a pi goes onward
to no machine. A take of `pi` crosses a link only to an end whose hello
says `takes_pi`: an end from before it can't read the take, which ends
its link, so the asking end refuses it there, as `NAME's mycelium is
too old to be asked to take pi`, sends nothing, and the machine takes
nothing. A node from before the kind, asked one at its socket, refuses
it as no request, its words naming the `unknown variant`.

`mycelium` is taken by the node's own link, `links/mycelium` in its
state folder, which its unit resolves as it starts the node. The
build runs as the node, so every key nix trusts is too many for it: a
public cache's is among them, for what a build needs. The build
itself must carry a signature of a key the node was started with,
`mycelium node --take-key NAME:KEY`, as nix writes a key it trusts,
with no space in it. The flag given again for each key, a build any
one of them signed is taken, as while one key takes over from
another; whoever holds any one of them decides what the node runs
as, so the node says in its log the names it takes builds by. The
node asks nix of the path alone with those keys alone trusted (`nix
store verify --sigs-needed 1 --option trusted-public-keys 'NAME:KEY
...' --option secret-key-files ''`, the last since nix also trusts
what the machine's own signing keys would sign), after it has
fetched it and before
the check of all it needs above, and a node started with no such key
refuses every take of mycelium before nix runs. A unit that gives
its node a key starts whichever build its link names, as below, and
a build from before takes refuses a flag it doesn't know, so a unit
gives the key as `MYCELIUM_TAKE_KEY` in the node's environment
instead, which such a build ignores, and which set to nothing gives
no key. Keys beside that one are the
words of `MYCELIUM_TAKE_KEY_ALSO` there: a build that knows one key
alone reads `MYCELIUM_TAKE_KEY` whole as that key, so given two in
it would take no build, and never the one that reads both. They are
read only beside a first key: with `MYCELIUM_TAKE_KEY` unset or set to
nothing the node is given none and says so, `mycelium: this node reads
no key from MYCELIUM_TAKE_KEY_ALSO: MYCELIUM_TAKE_KEY names no first
key, and the keys beside one are read only beside it`. A first key
of blanks is no first key either, and since a unit that names one
means a key the node says that too, whatever stands beside: `mycelium:
this node reads no key from MYCELIUM_TAKE_KEY: it holds blanks alone,
which name no key, so this node takes no build of mycelium`. So from
this build on a first key set to nothing keeps a machine out of takes
whatever the second holds, and a node of this build started beneath
one from before the second variable, which leaves it in the
environment of all it starts, reads no key from it there. The builds
between, which know the second variable and are from before this
rule, read it alone, so a unit that keeps a machine out of takes
clears both, which is right on every build. What is
no key as nix writes one, by the flag or a word of either variable,
leaves the node none at all: it says which in its log and starts,
since a node kept down could be mended by no take. A node given
either there, or
`MYCELIUM_START_COUNTED` or `MYCELIUM_OWN_BUILD` below, starts
itself again with each as its flag (`--take-key`, `--start-counted`,
`--own-build`) and with none of them in its environment, so nothing
the node starts is given them. A take
has a floor, ordered by commit time, not by ancestry: the build says
its revision, its commit's time in whole seconds, as the file
`share/mycelium/revision`, inside the signed path, since a cache's
times are signed by nothing; a build from a tree with no commit to
time says 0, which is none. One that says none, or a revision older
than the one the build the node runs says, is refused; one as new is
taken, whichever commit either came of. A node that can't say the
revision it runs, since the program it is lies in no build of its
store or its build says none, takes no build of mycelium and fetches
none: it can't tell a take forward from one back. It refuses by its
machine's name, saying what it runs and that a switch which names a
build for its nodes that says its commit mends it, as does making a
cloud machine anew from an image that holds one, and that no call of
mycelium's does. A take of the build it runs by its link already is
still answered. One that says a revision more than a day
past the machine's own clock is refused too: once taken it would be
the floor, and no build made before then could be taken after it.
Then, and only of a build the floor passed, the node runs the build's
own program: only a build that can prove itself is taken, so its
`bin/mycelium ssh --acts` must name `frame Take`, and one from before
takes, or another program of that name, is refused. The acts are the
build's own and no realm's, so a build lists them with no realm said;
the node names its own realm in `MYCELIUM_REALM` as it asks all the
same, for a build from before that, which lists them only in a realm.

A `harness` is held to the same floor, before its unit is asked
anything: it says its revision as the file
`share/agentic-harness/revision`, as a build of mycelium says its
own, and is held against the harness the profile
`/nix/var/nix/profiles/node-harness` names, through its links. One
that says a revision older than that harness says, or one more than a
day past the machine's own clock, is refused. One that says none is
refused only where the harness the profile names says one: a machine
whose harness says none, as every harness did before any said its
time, takes another that says none as it did before, and from the
first it takes that says one, never one that doesn't. A machine with
no such profile never took a harness, so its first is held to its
clock alone; one whose profile names a harness that can't be found
takes none, since nothing says what a take would go back from, until
the profile is mended by hand, but for one whose links end at a build
the store holds no more, as one swept after its unit took it: that
machine's next harness is held to its clock alone, and the node's log
says what the profile named. The node reads a harness's revision
only once nix has fetched the path and found it signed, the store
holding it already or not, since until then the file is anyone's: the
refusal comes after that and before the unit is asked. Nix holds the
fetched path against its collection by a root of the node's own,
`node-harness.fetched` or `node-pi.fetched` beside the node's link,
from the fetch until the node has read the unit's word of it. A build
the unit says the store lacks is fetched and asked of the unit once
more, and then refused as the unit said. The node's
takes of a harness come one at a time, each waiting on its unit, so
none moves the profile under another's floor. The unit itself holds
no floor: it starts whatever the profile names, and a hand that moves
the profile on the machine, as root may, is held to none. A `pi` is
held to the floor as a harness is, by the file `share/pi/revision`
against the pi the profile `/nix/var/nix/profiles/node-pi` names, one
that says none taken where that one says none too, as every pi has so
far.

A harness that passed the floor and is wrong all the same has no way
back by a take, as the floor refuses the harness before it. The way
on is a newer harness, built from a commit that undoes the fault,
which every machine takes as it takes any; the way back is root's, on
the machine, moving the profile to an earlier generation.

The floor refuses the build before a bad one, so the way back from a
build that passed its trial and is wrong all the same is by hand, on
the machine: make `links/mycelium` a link to what
`links/mycelium.before` names, which nix keeps rooted, or take the
link away where there is none, for the image's own mycelium; see that
no `links/mycelium.was` is left, and restart the node.

While it checks the path the node has nix root it as
`links/mycelium.fetched` (`nix-store --add-root`), which it takes
away once the check ends, and which a node removes as it starts,
where one stopped in a check left it. Only where every check passed
does it have nix root the build
the link names as `links/mycelium.before`, and the build taken as
`links/mycelium.taken`, since nix collects
a build nothing roots, so a build refused moves neither; where the
link then can't be pointed, both are put back as they were, the root of
the build taken first and the other only once that is back, so a build
the node runs that a root held stays held throughout. Where one can't be
put back the log says which, and how it is left: `mycelium: ROOT isn't
put back as it was before a take that wasn't made`, then of
`links/mycelium.taken`, `so it and BEFORE stand as that take left them
until one that is made moves them`, and of `links/mycelium.before`, `and
stands as that take left it until one that is made moves it; TAKEN is
back as it was`. Where
nix can't root the build the link names, and `links/mycelium.taken`
names that build, the take is refused, since that root is the one
about to move and the build the node runs would be held by nothing.
Where `links/mycelium.before` names that build already, as a
point-back leaves the build gone back to, that root holds it still
and stays, and the take goes on.
Where a hand pointed the link at it, nothing held it before, and the
take goes on with nothing rooted as `links/mycelium.before`: what an
older take rooted there is no build the link named. It makes
`links/mycelium.was` a link to the
build the link named, or to the build the node runs where there was
no link, or to `none` where that is no build of the store. Where a
link of its own with another machine has stood within the three
minutes a silent link is kept, it leaves the empty file
`links/mycelium.linked`, and removes it where none has. It leaves
`links/mycelium.onward-to`, a file that holds the take, where the take
named machines for the build to go onward to or said every worker
machine, and `links/mycelium.onward`, a link to the path, only where it
said every worker machine; it removes what stands at either where the
take didn't. Then it points the link at the path, by a sibling link
moved over it, taking away again the word and whatever else it laid
where that or the record before it can't be
written,
answers `restarting` and stops as its service manager's stop does.
What starts the node must start it again however it ended. While
`links/mycelium.was` is there the build the link names is on trial,
and another take of either kind is refused, saying to ask again once
the first has ended: a harness says how it ended in the same `taken`
fact, and taken meanwhile would write over what the trial's waiter
reads. A take of the build the link names and the node runs, with
none on trial, points at nothing and restarts nothing: it is
answered `took` at once, asked nothing of nix, and the `taken` fact
is left as it was, since nothing here changed and the fact may be
another take's ending its asker has yet to read; so a machine that
asks what it has loses no node to it. A build the
link names that the node doesn't run is restarted on, and one the
node runs by no link is pointed at, as any other. So is one that
stands `unproved`: taken again it stands trial again, which is the
one way it is proved. That is said by `links/mycelium.unproved`, a
link to the build, until a trial passes: of that build, or of one
taken after it, which the link names from then. Another build taken
meanwhile and pointed back to it leaves it. It is said by the
`taken` fact too while that is the last ending, which is all that
says so where the link couldn't be written. Tried again and failing
again, the build stands `unproved` still: it was the build before
that trial too, so there is no build to point back to.

A build on trial started a second time before it proved itself
crashed or was stopped first, and is pointed back: the link is made
to name what `links/mycelium.was` names, or taken away where that is
no build of the store, with `links/mycelium.before`, which then
names no build to go back to, and `links/mycelium.was` and
`links/mycelium.started` are removed, whether or not a root could
be. `links/mycelium.taken` is
removed too where it names the build pointed back from, by the node
that points back or, where what starts the node did, by the node it
starts next; a build that stands `unproved` stays rooted. Where what
starts the node pointed back to a build from before takes, that build
reads neither: `links/mycelium.taken` and
`links/mycelium.pointed-back` stay, and the `taken` fact says nothing
of it, until a build that knows takes starts there. Something
must count the start
for that, with the empty file `links/mycelium.started`. Where a
unit's own script starts the node, and gives it a key to take by,
it counts before it starts
anything, so even a build that dies at once is pointed back; it sets
`MYCELIUM_START_COUNTED` for the node it starts, which then counts
nothing, and leaves `links/mycelium.pointed-back`, a link to the
build it pointed back from, for the node it starts next to say as
`pointed back` and remove. Any `links/mycelium.onward` or
`links/mycelium.onward-to` the take left
is the word of no trial from then: the script takes the link away as it
points back, and a node that starts with no build on trial takes away
whatever stands there, as one from before the word leaves it and a
hand going back may, saying in its log what it took away and what that
named, `mycelium: FILE, left with no build on trial and naming WHAT, is
taken away`, `WHAT` a build's path or `no build`. Where it can't, its
log says that, and that no build of mycelium is taken there until a hand
takes it away, since each take clears the word before it lays its own.
Only a `links/mycelium.was` that isn't there says no build is on trial:
beside one that stands and can't be read, the word is left. A node
started
without that variable
counts its own start, and one that finds a start counted points the
link back and ends badly, to be started on the build before. There
a build that dies before it counts is started again on itself. A
node does either only once it has bound its socket, so one started
by hand beside the node that serves ends there, and leaves the trial
as it found it.

A node that starts with a build on trial and whose own program is
not that build's was started by something that reads no link, or by
a unit that gives its node no key to take by (below): it
points the link back and runs on, saying so as `pointed back`. The
build on trial asks its own socket what `mycelium health` asks, its
machines and its sessions, on a thread and a clock apart from the
node's. Its clock starts once the node takes clients, having read what
its store holds, which a busy node may read for minutes; one that takes
none within 15 minutes of its start is failed as unanswered. Answered
within two minutes of taking clients, it removes `links/mycelium.was`,
`links/mycelium.started`, `links/mycelium.onward` and
`links/mycelium.onward-to`, and
`links/mycelium.unproved`
whichever build that names, and the take stands; where the link no
longer names the build by then, pointed away by another hand, it says
`pointed back` instead and stops, to be started as what the link
names. Refused, or
unanswered by then, it points the link back and stops to be started
on the build before, and is ended if it hasn't stopped a minute and
a half later. A link that can't be pointed back is left, as is one
whose build was the build before its trial too, a build tried again,
which has none to go back to and stays held by nix as the build
taken; where another hand pointed that build's link away by then,
the link is left as it was pointed, `links/mycelium.taken` and the
trial are removed, and the node says `pointed back` and stops, to be
started as what the link names. The node otherwise runs on as the
build taken, never restarted onto it: it removes
`links/mycelium.was` and `links/mycelium.started`, so a later take is
not refused for a trial that can't end, having first made
`links/mycelium.unproved` name the build, and says the take ended
`unproved`.

A build that answers its own socket and links with no machine would
leave its node out of reach of the take that fixes it. So where
`links/mycelium.linked` is there, the build on trial has proved
itself only once its socket has answered and a link with another
machine has stood since this start: one let in, or one that stayed
up through the restart, as a link another machine dialled does, and
was heard since. It has five minutes for both, not two, since a link
that stayed up says so by its second minute and one dialled again
comes when its dialler next tries, and it removes the file with the
other two however the trial ends. A node with no link as it took
the build proves itself by its socket alone.

What starts the node starts what the link names for as long as it
names it and the unit gives its node a key to take by, so a build
taken is started over every build the unit
comes to hold after, by a new configuration or a new image, until
the link is let go. A unit that gives its node no key starts its
own build whatever the link names, since such a node takes no
build. It leaves the link as it stands, so a start given a key again
goes by it, and where the link names anything but the unit's own
build it tells the journal so at each start, with the files to
remove to stay back. A unit says its own build, the one it starts
where the link names none, as `MYCELIUM_OWN_BUILD` in the
environment of the node it starts, a store path, which set to
nothing says none. A node that runs the build its link names, and
finds its unit's own says a newer revision, removes the link, and
`links/mycelium.was`, `links/mycelium.started`, `links/mycelium.linked`,
`links/mycelium.onward`, `links/mycelium.onward-to`,
`links/mycelium.stood` and
`links/mycelium.unproved` with it, and
both of nix's roots, so nothing
there names a build to go back to; it says so as `let go`, and ends
badly, to be started as its unit's own. Once the link is gone it
says so whatever else couldn't be removed, which it logs. Where the
two say the same
revision, or either says none, the link stays, and where the unit's
own is another build than the one the link names the node says so in
its log at each start: that it runs the build a take pointed its
link at and not its unit's own, naming both, and which it was, that
its unit's own says no revision, that the taken build says none, or
the two revisions. A node told no build
of its unit's keeps its link until a hand removes it.

`taken` is `{"kind", "path", "ended", "why"?, "at"}`: `ended` is
`took`, or `pointed back`, `unproved` or `let go` with `why`:
`unproved` where the link still names the build, which couldn't be
pointed back or was the build before its trial too, and `let go`
where the node removed its link for its
unit's newer build. `at` is when, to the second. It
is kept as the machine's `taken` fact, which is the record, since a
node that restarts answers before it knows. An answer alone may say
`restarting`, or `kept its own` with `why` where a worker machine was
passed another build of the revision it runs, or `on trial` with `why`
where one was passed the very build it has on trial, and none of those
is ever kept. The node asked to have another machine take mycelium so
waits, once that machine says it restarts or that it has the build on
trial, or its link drops after the ask went, until the machine's `taken`
fact names the path, differs from the one it said before the ask,
and ended no earlier than the machine said it restarts, and answers
that. After ten and a half minutes it refuses instead, saying the
fact hasn't said how the take ended and says once the machine's link
is back. The wait counts each stop of the node at the 90 seconds
systemd allows one unless its unit says another, which ends a node
still draining whatever its `--lends-drain-within` says; a machine
whose unit allows a stop longer may say its fact after its asker was
refused. Where the link dropped before any answer, the refusal says
the machine may still be fetching the build, which the wait doesn't
cover. A
machine asked to take mycelium itself answers `restarting` alone.

A build a worker machine proved stays with that machine unless its take
asked otherwise. **A build goes onward only where its take asked for
that, and only to the machines the take names**, which `mycelium take
--onward MACHINE,MACHINE` says: a `"Take"` request and a link's `Take`
frame carry `"to": [MACHINE, ...]`, the machines' names; each end that
hands a take on hands on the names as it heard them. A worker machine
that proves such a build asks those of the machines named that stand
beside it, in its reach, each asked a take that names the same machines,
so each passes it on in its turn and the build reaches no machine the
take didn't name. A take names at most 64 machines, each in at most 64
bytes of ASCII letters, digits, dashes, dots and underscores. One that
names more, or names one otherwise, is refused by the node asked: `a
take names at most 64 machines to go onward to, and this names N`, or `a
take names each machine it goes onward to as a machine is named, in at
most 64 bytes of letters, digits, dashes, dots and underscores; named
otherwise: N of the M this names`. The refusal says none of those names,
and neither does a log: a line that says a take's machines is written
before the take is judged, and on each machine it goes on to, so it
names only those named as a machine is and counts the rest, `, and N
named as no machine is`. `mycelium take --onward-to-all` asks for every
worker machine in reach of each machine that takes the build, in so many
words, written `"onward": true, "to_all": true`.

The bare word, `"onward": true` with neither, is what a client or a node
from before machines were named says, and it names none. `mycelium take
--onward` with no machines is refused where it is typed, and a `"Take"`
request that says it is refused by the node asked, before anything is
fetched or crosses a link: ``a take
that goes onward names the machines it
may reach, and this names none: say `--onward MACHINE,MACHINE`, each a
machine's name, or `--onward-to-all` to have every worker machine in
reach of each machine that takes it asked``. Where a link's end hands it
on, for a node from before, which can say no
other, the build is taken, since that node
asked this machine, and goes to no machine from it: the node says
`mycelium: the take of PATH asked for it to go onward and named no
machines, as one said to a node from before a take named its machines;
it is taken, and goes to no machine from here`.

The bare word crosses no link from an end that knows machines are named.
Its own node refuses the word and hands it none, and where a node from
before hands it one all the same, the end of the link that would write
it answers the take itself, asked by a client or passed on, and writes
the other machine nothing: ``a take
that goes onward names the machines it
may reach, and this names none: say `--onward MACHINE,MACHINE`, each a
machine's name, or `--onward-to-all` to have every worker machine in
reach of each machine that takes it asked;
so MACHINE is asked nothing``. An end from
before machines were named would read the bare word as every worker
machine.

A take that names machines is never written with `onward` beside them,
and one read with both is of the machines. An end from before machines
were named drops `to` unread, so it reads a take of the one machine,
which the take named, and passes nothing on: a bound said to an older
machine is kept by that machine going no further, and is never read as
the bare word. `onward` with `to_all` such an end reads as the word it
always passed a build on by, and its node lays the link it always laid.
A build from before machines were named reads that link as every worker
machine and passes itself on. This build and each after it read that
link as the bare word, since the node that laid it knew of no machines
to name, so the word ends at that machine, as below. Neither word so
carries this build or a later one past a machine whose node is from
before machines were named: that machine takes the build and passes
nothing on, and each machine past it is asked by name. A node from
before machines were named that is asked at its own socket to have
another machine take a build drops `to` the same way and hands on a take
of the one machine, with nothing said of that.

A node that takes a build whose take named machines or said every worker
machine leaves `links/mycelium.onward-to` beside its link as it points
it, a file that holds the take as JSON, written whole and moved into
place, having taken away any an earlier take left, so the word outlasts
the restart. Where the take said every worker machine it leaves
`links/mycelium.onward` too, a link that names the build, which is all a
build from before machines were named reads; a take that names machines
never leaves that link, since such a build would read it as every worker
machine. The node that starts as the build reads the file as it starts,
and it counts only where it holds a take of the build on trial. With no
file, a link that names the build on trial is the bare word, left by a
node from before machines were named, and the build goes to no machine,
the reason said `its take asked for it to go onward and named no
machines, as one said to a node from before a take named its machines,
so it goes to none: ask each further machine to take it by name`. As its
proof ends the node is told of a take that named machines or said every
worker machine, and passes the build on as below. Of a build whose take
said nothing the node is told nothing, asks no machine, and says once in
its log `take passed on no further: mycelium at PATH, which this node
proved: its take asked for no passing, and a build goes onward only
where its take asks`. Where something stood in the word's place as the
build started that wasn't this take's, the reason said is that instead,
and what it was. Of the link with no file, `a link to OTHER, which isn't
it` or `no link, naming no build`: `LINK stood as WHAT, so its take is
read as asking for no passing; one that did ask was heard by a node from
before the word named its build, and each machine is then asked by
name`. Of the file, which no node from before writes: `FILE stood as
WHAT, so its take is read as asking for no passing, and each machine is
asked by name`, where WHAT is `the word of a take of OTHER, which isn't
it`, `no take's word`, `no plain file`, `N bytes, more than the 16384 a
take's word is kept in`, `a file that can't be read (WHY)`, or `a word
no take is asked with (WHY)`, WHY there being the words a node refuses
such a take in. The file says which machines restart, so it is read only
where it is a plain file of at most 16384 bytes, never through a link
and never waiting on what is no file, and what it holds is judged as a
take asked at a socket is: more machines than a take may name, or one
named as no machine is, make it no take's word. It is written as
`links/.mycelium.onward-to.new` first, made new each time with whatever
stood at that name taken away, so it is written through no link left
there. What a file or a link says of a build is said in a log on one
line. That is how a take `--onward` ends where the node asked ran a
build that wrote the word as an empty file, the builds from the word's
first to the one before it named its build: the build is taken and
proved, goes to no machine, and asked again is answered `took` and
passes nothing, so each machine is asked. A take that says nothing of a
passing is so a take of the one machine, whoever asked it, and a worker
machine no take reaches so gets its builds from the machine that made
it, which asks each, or by following its records (`mycelium follow`).

The word asks a passing and decides nothing else. Whether a machine
takes a build is its key's and its floor's to say, as of any take, and
its `links/mycelium.alone` holds a build there whatever the take asked,
as its `links/mycelium.stays` has it take none passed to it (below). A
build goes on only as its proof ends, so a take answered with
no restart, `took` of the build the node runs already, `kept its own`
or `on trial`, passes nothing on, whatever it asked. Each node asked
says the word in its log after the path, since such a take restarts
more than the machine it names:
`, to go onward to MACHINE, MACHINE`, at most
eight of its machines and then `and N more`; `, to go onward to every
worker machine`; or `, to go onward, naming no machines`. A `harness`
asked to go onward is refused by the node first asked, before anything
crosses a link: `a harness goes onward to no
machine: a worker machine passes on only a
build of mycelium, which its own health proves, so ask each machine to
take this one`. A `pi` is refused alike, the sentence opening `pi goes
onward to no machine`.

That hold is the taken build's own. A node that restarts on a build from
before it still passes that build on, and a worker machine still takes
what such a machine passes it, held to its own key and floor as before.
So a build from before it, asked of one worker machine, still reaches
each that hears a machine beside it, until each runs a build that holds
it. A machine that runs one refuses an older build by its floor, and
passes on what it takes from a machine that runs none only where that
machine's take said `onward`, which no build from before the word says.

The word is the taken build's own too. A build that holds the hold and
not the word reads past `onward`, lays no mark and passes nothing on, so
a take that asks onward of such a machine is a take of it alone, with
nothing said of that; and what it hands on over a link it hands on
without the word. So a build goes onward from machine to machine through
those that run a build with the word. A machine that runs one with the
hold and without the word takes it and passes it no further. A machine
that runs one from before the hold passes it on once more, without the
word, and each machine that takes it from there passes it no further.

How a take went is each machine's own to say, so that whether a build is
good for every worker machine is read from the machines themselves. Any
machine a link proves may ask it, and so may one the asked machine's
node dialled by a provider's program: `{"Stood": {"machine"}}` at a
node's socket, which `mycelium stood MACHINE`
asks, answers for the node's own
machine from what it kept, and for another as that machine's node
answers over the link reaching it (`Stood`, A Link), whole or not at
all. A session on a worker machine, which has no node socket, asks the
same line of its node's worker socket, and is answered the same where
its hold reads the realm (The Worker Socket): whoever judges that a
build is good for every worker machine runs on any of them, and hears
there the machines its node may ask (`Stood`, A Link). Of two worker
machines the one that dialled asks the other nothing: its node's refusal
opens `HERE takes OTHER's word of how its take went only where`, which
is HERE's own and says nothing of how OTHER's take went, where what
OTHER refused is said as OTHER said it. A hold that reads its own
machine's cells alone, the strict fence's among them, is refused it as
it is the machines, of its own machine too, since the answer names that
machine's build, its lender and how many sessions it holds. Whoever
asks reads the answer at its own node, and the other machine's end chose
each word of it, so the node passes on only an answer in the shape a
machine says one. One that says another machine's name is refused,
`MACHINE answered how its take went under another machine's name, so
nothing of what it said is passed on`. One with a word out of shape is
refused, `MACHINE answered how its take went in words shaped as no room
says them, so nothing of what it said is passed on`: a path past 4096
bytes, a commit that isn't forty lowercase hex digits, a time not shaped
as `2026-12-07T05:00:00Z`, a `why` past its bound, a lender's name past
255 bytes, or any of them holding a character a log line would escape.
An answer to anything else is refused, `MACHINE answered how its take
went with an answer to something else, so nothing of it is passed on`.
Why a machine answered nothing is that machine's choosing too, so it is
passed on plain and bounded: each character a log line would escape
is said as a space, and 600 characters of it are passed on, with a
space and `(cut short)` after them where it held more. The answer
is `{"Stood": stood}`, and `stood` holds every word below each
time, null where the machine can't vouch for it; none is left out, and
none says nought for what isn't known:

- `machine`: the machine that answers.
- `at`: its clock as it answered, UTC to the second.
- `path`: the build its node runs, where that is a build of its
  store.
- `commit`: the commit that build says it is of, forty hex digits,
  which a build says in `share/mycelium/commit`. Null from a build
  made before one said it, and from one built of a tree with changes
  no commit holds.
- `revision`: the revision that build says, its commit's time.
- `since`: when the node that answers began.
- `took`: when the take that brought the build pointed the node's
  link at it.
- `passed_on`: whether a machine beside this one passed that take on,
  saying its node proved the build, as the end of the link that handed
  the take said (`vouched`, The Socket): `true` where that end held
  the asker as such a machine and heard it say so, and `false` of a take
  asked of the machine by name alone, and of any its node held as none
  passed on, as one asked at its own socket is. Null where the machine
  can't say: the end couldn't tell or runs a build from before the
  word, or a node from before the word kept the take as one passed
  on, which it kept a take by name as too. So a machine a build with the
  word was passed on to reads null, the node before it having kept
  that take, until a later take points its link, handed by an end
  that has the word; a take answered as taken already, on trial or
  kept writes nothing.
- `proved`: when the build's health passed. Null while it is on
  trial, and for good where it stands unproved.
- `restarts`: how many times the node started on the build after
  the first since its take. A crash and a stop both count.
- `went_back`: `{"from", "commit", "at", "why"}`, the build the machine
  last took and went back from, the commit that build says, when its
  link was pointed back and why, where the machine runs another build
  now. `why` holds what a health check printed, so it is kept as its
  first 600 characters, a space for each control character, line
  or paragraph separator and format character among them.
- `before`: how many sessions the machine held as the take pointed its
  link.
- `now`: how many it holds as it answers, parked ones too.
- `lender`: the machine its node was told it borrows model calls
  from as it started.
- `kept`: whether every session held as the link was pointed was
  held as the build's health passed. It is judged once, then, by
  each session's id, so a session that ends after says nothing here,
  and one that starts after mends nothing.

`took`, `passed_on`, `proved`, `restarts`, `before` and `kept` are
of the take of the build the node runs and of no other. They are
null where no take brought it, as of a unit's own build; where the
machine went back from the build it took, which `went_back` then says;
and where a node from before this record took it. So `took` null
with `went_back` null says the machine kept no record, and never that
its build is on trial.

The machine keeps the record in `links/mycelium.stood`, JSON, written
whole beside it and moved into place as a take points the link, as the
node starts, as the build's health passes and as the link is pointed
back. It holds the ids of the sessions held before, which never leave
the machine, so it is written for the node's own account alone, mode
0600. A record that can't be written fails no take: the log says
`mycelium: how the take of PATH goes isn't kept in FILE, so this node
says less of it when asked: WHY`, and the machine then answers null for
what it didn't keep. It is read only where a plain file of at most 1 MiB
stands, opened following no link, and believed only of the build it
names. What it holds leaves the machine, so it is believed only whole: a
path of at most 4096 bytes with no character in it that a log line would
escape (a control character, a line or paragraph separator, a format
character), a commit of forty lowercase hex digits or none, each time
shaped as `2026-12-07T05:00:00Z`, and a `why` within its bound. With one
word of it out of shape the machine answers as one that kept no record.

The command prints `stood` alone on one line and ends well. Where
the machine or a link refuses, the machine isn't reached (`no link
reaches MACHINE now`), or either end is too old to say it, it prints
nothing on its output, says why on its error output and ends badly, so a
line read from it is always a machine's own word.

The rest of this section, down to the mark, says what a node told of a
proof does, which is a node whose take asked for the build to go onward.

A node told of a proof passes the build on, to the machine it dialled
and to the machine that dialled it alike: a take crosses a link from
either end, and the end a machine dialled is handed it by its node on
the `Carry` connection (The Socket). Of two worker machines each told of
the other only the name that sorts first dials (The Store), and the pair
holds that one link; a build crosses it either way, so a machine there
passes a build to the machines whose names sort before its own as to
those after. A machine whose link here is older than a carried
take is asked none: the passing node answers for it that its link is too
old to carry a take, and its log says that as that machine's ask ends.
That link runs on the passing machine, where that machine's dial started
it: it is the mycelium the passing machine's own configuration
installed, which its way in runs, and not the build its node took. So it
carries a take only once the passing machine is made from a
configuration that holds a build that does, whatever its node takes
since, and remaking the machine named changes nothing.

A node told that its own health proved a build it took, so that its
take ended `took`, asks the machines beside it to take the same build,
as its own node's `"Take"`. A machine beside it is a machine it
reaches that declares itself a worker, where this machine does too, and
that says the kind of system and the architecture this machine is, since
a build is one kind's and a machine of another would fetch it whole to
refuse it, but for three: the machine kept as having made this one, a
worker of its own by its way in, which a machine this one made is, and a
machine whose `taken` fact names this path already, however that take
ended. A machine that can't read which machine made it asks no machine
at that look, and neither does one whose declaration stands and can't be
read, which says that and not that it is no worker machine: `what HERE
declares can't be read (WHY), so whether it is a worker machine, which
alone passes a build on, can't be said`. Such a look ends nothing, since
a node out of descriptors just after it restarts reads so for seconds:
each is read again at the next look, as the machines' facts move or an
ask comes back. A machine beside is passed the build only over a link
whose far end something proved, by the key it came in by or by this
node's dial of a line of its SSH file, as that machine hears one only of
an end something proved. To any other the link writes nothing, so an end
that only says a machine's name learns no path and holds no turn, and it
answers its node `HERE passes no build on to MACHINE: nothing proved it
is MACHINE, neither the key this link came in by nor this node's dial of
a line of its SSH file`, which ends that machine's turn as a refusal
does. A take a client asked is held by none of that: the machine that
made a worker machine may dial it by a program, which proves no name,
and that machine judges that take itself.

**A build goes to one machine at a time.** The machines are asked in the
order of their names, each only once the one before it answered, and a
machine that restarts on the build answers as its own trial ends,
minutes on. A machine that took the build, one that refused it before
any trial and one whose ask never left this node each let the next be
asked, and one that hasn't answered holds the turn until the five
minutes end. A machine whose trial of it failed, which it answers as
`pointed back` or `unproved`, ends the passing for that proof: no
machine after it is asked, and the log says `MACHINE's trial of it ended
ENDING, so no machine after MACHINE is asked`. The same is read from a
machine's fact: where a machine beside this one, in reach or not, says
its last take was of this path and ended so, the build is passed to no
machine, `MACHINE's last take was of it and ended ENDING, and a build
whose trial failed on one machine is passed on by no machine that knows
of it`. Where the machine that failed is one this node asked, its answer
and its fact reach the node together, and whichever is read first closes
the passing, so either line may be the one said.

Each machine is asked once for each proof: those in reach as the proof
ends, and each that comes into reach within five minutes of it, since
the links a restart dropped come back one by one. No machine is asked
once the five minutes are over, whatever came back as they ended; asked
one at a time, with each answer minutes on, they reach one to three
machines, which is the reach meant: each machine that took the build
passes it on by itself. A take crosses a link from either end, so a
machine that took it asks each machine beside it, whichever of the two
dialled; a machine whose turn never came then waits for one of those,
for the machine that made it, or for the next build a machine proves.
A machine whose ask never left this node, as where its link
dropped again between the look that found it and the ask, heard nothing,
so it is asked again once the machines' facts have moved and its turn
comes, three times at most for a proof; an ask that reached its link is
never asked again, however it ended. The node's log says each ask and
its end, `take passed on to MACHINE: mycelium at PATH, which this node
proved`, `take passed on to MACHINE ended: mycelium at PATH: ENDING` and
of one that never left, `take passed on to MACHINE never left: mycelium
at PATH: WHY`; and once why a build is passed no further, `take passed
on no further: mycelium at PATH, which this node proved: WHY`, which as
the five minutes end says `it asked N machines in them`, or `it asked N
of the M machines it found in them, and no ask of the others left this
node` (`the other`, of one), or `it asked
N of the M machines it found in them,
and the turn of the others never came, each asked only once the one
before it answered`, or, of both, `it asked N of the M machines it found
in them, no ask of U left this node, and the turn of W never came, each
asked only once the one before it
answered`, or `it found no machine to ask
in them`, or `no ask of the N machines it found in them left this node`;
and after any of those, where a machine an earlier look found was named
by the last look no more and was asked nothing, `; 1 more it found had
left its reach, or had the build by another machine, before its turn
came`, or `; N more it found had left its reach, or had the build by
another machine, before their turn came`; and last, where a look
couldn't read, `; 1 look in them asked no machine, since WHY`, or `; N
looks in them asked no machine, the last since WHY`. A machine whose
turn never came is one the last look that read still named and nothing
was asked of: it waited behind a machine yet to answer. One that left
this node's reach, or took the build from another machine, before its
turn is counted in no M, U or W and said in that clause of its own, so
each machine said to have waited could still have been asked. A machine
counts as asked unless its every ask never left this
node: one that answered, one this node answered for where its link is
too old to carry a take, and one yet to answer each count. A node asked
to stop passes no further once it takes no more clients: it asks no
machine after that, an ask already with a machine is that machine's to
finish, and in place of its closing line it says once `take passed on no
further: mycelium at PATH, which this node proved: its node stopped
before the passing was over, so a machine it had yet to ask is asked by
no node, until one is asked to take the build`. A node asked to stop
takes clients until what it lends has drained: what its lend file lends,
for as long as its `--lends-drain-within` says, a minute unless it says
another, and then what it was handed to lend, a minute at most. It
passes on until then, so a machine may still be asked two minutes after
the stop was, or later where that flag is raised; and a node its service
manager kills first says neither its closing line nor this one. Once it
starts again it asks no more: what it proved is kept
nowhere but in the node that proved it.

Who passed a build on decides nothing where it is heard, but for a build
of the very revision the machine runs, which a machine keeps its own
over (below). The machine asked
fetches it, holds it to its own node's
keys (`--take-key`) and to its own
floor, proves it by its own health and points back by itself, as it does
a build the machine that made it asks it to take. No word of the build
the passing machine ran before goes with it: a machine running a newer
build fetches an older one passed to it, refuses it by the floor and
passes nothing. A machine whose link names the build already answers
`took`, proves nothing and so passes nothing; one with a build on trial
answers that it is and takes nothing. Only the end of a node's own proof
passes a build: never one it was asked and refused, pointed back from or
left `unproved`, and never a harness, which nothing a node can tell
proves. So a build goes round once, at most an ask from each machine to
each other, and a machine where it fails its health is tried again by no
machine that has heard its `taken` fact name it, and ends the passing of
each that has.

What is said here of the passing machine is what its node does, and a
machine asked by a build older than the word `passed` can't tell that
node's passing from a take some process asked at the passing machine's
socket: a machine that hears the word refuses one without it (below),
and this is a second hold beside the word, for the machines that don't.
So the node of a machine that declares
itself a worker sends a `"Take"` asked at its socket to another machine
only where its own link, since the node started, said that machine is a
worker of its own by its way in, which no machine beside it is, or where
the take is of `mycelium` and names that machine among the machines it
goes onward to; any other
it refuses, `HERE declares itself a worker, and a worker asks another
machine to take a build only where a link this node dialled says that
machine is a worker of this one's, which none says of MACHINE now: if
MACHINE is one, its link says so as it comes back after this node
starts, so ask again then; if it is a room beside this one, ask it a
build of mycelium and name it among the rooms the build goes onward to,
`--onward MACHINE`, which it takes as one passed on; if neither, ask at
MACHINE itself, or at a machine that declares itself no worker, which
this holds to nothing`,
and its log says who asked. Only this node's own
dial of a worker it made lays that mark: a machine that dialled this
one, and one it dialled by a line of its SSH file, never has it, so the
refusal names a wait only for a machine that is such a worker. A worker
of its own is marked so only as its link comes back to a node that
started, so a take of one asked just after a restart is refused until
then, and is asked again as the refusal says. It goes by
no record of the machine named
and by nothing the asker writes, the machine it says it asks for among
that, so a machine the node holds no word of is asked nothing either;
and it turns away takes that crossed before, of each machine that is no
worker of the asking machine's by its way in: a lasting machine it
dialled and a machine it made for the person are two, since a machine
that costs money declares itself a worker whether or not a person works
at it. A take of `mycelium` that names such a machine among the machines
it goes onward to is let by here, the node keeping no word of what a
machine declares, and only once the node read that this machine declares
itself a worker; it is turned away by the end of the link it would
leave over, which heard that machine say what it is (below). The node
tells that end the take was asked by name, a word (`named`) that
stands only between a node and the end of its own link: no request at
a socket and no frame on a link holds it. The one machine the node
does keep word of, the one its own record says made this machine, is
asked none: `HERE asks MACHINE to take no build by name: MACHINE made
HERE, by HERE's own record, and a worker asks a build by name only of a
room beside it; ask at MACHINE itself, or at a machine that declares
itself no worker`; and where that record stands and can't be read,
`HERE can't read which machine made it (WHY), so whether MACHINE is a
room beside it can't be said, and it is asked no build by name`. A
machine this node made for the person, which declares itself a worker
and didn't make this one, reads to the end as a machine beside it; it is
held by what proved the link, and a provider's program proves no name.
That holds a session on a worker machine for as long as that machine's
own declaration stands: one that fails to read holds as a worker's does,
the refusal then opening `HERE can't read what it declares at FILE: WHY;
it may be that it is a worker`, where `WHY` is as the read that failed
says it, `it isn't a plain file` of a folder, a pipe or a device
standing there, which is never waited on, `it holds more than 16777216
bytes` of a file longer than that, of which nothing is read where it
says so itself and a byte past it at most where it holds more than it
says, or `it stands, and a read of it gave no declaration` of a file
that read and gave none; so a lasting machine whose declaration stands
and fails to read, as one in a shape its build doesn't read does,
refuses a take of every machine that is no worker of its own until it is
mended. Only one that isn't there holds nothing, which a session
that may write the files of the node's account can bring about. It holds
nothing that runs as the node or holds its key, nor a take of the
machine itself, which any process at its socket may ask: a build that is
signed, above the floor and healthy there is proved as any is. And
a passing goes by the records the node keeps of the machines beside it:
which of them are worker machines, that a machine's trial of the build
failed, and how a machine that restarted on it says its take ended.
Whoever may write those records can so have a machine the node reaches
that is no worker of its own asked as a machine beside it, which judges
the ask for itself; can end a build's passing, by a record saying a
trial of it failed; and can have the next machine asked while the one
before is on trial, by a record saying that one took it. A session may
write them where it runs as the node's account does, as on a machine a
person works at; on a worker machine, where the node's state is an
account's of its own, no session's account may. A process that leaves
the node no descriptor to read its declaration with holds a passing as
well, for as long as it does. Against all of those a machine is held by
its own key and floor alone. Key and floor hold
what a machine restarts on and not what it fetches: the build is fetched
before its signature is read, a take waits its turn behind one under
way, and a machine spaces nothing its siblings ask. The floor refuses an
older build and takes one of the same revision, which is how the machine
that made a machine moves it sideways. A build a machine beside it
passed on is held to one thing more: where it is another build of the
very revision the machine runs, the machine fetches it, checks it and
leaves it, answers `kept its own` with why and keeps no `taken` fact,
since two signed builds of one commit would else be swapped between two
machines without end, each proving the other's and passing it back. A
machine's node tells the two apart by what the end of its link says of
the take: one it says is `passed`, as it does of a take that said so or
that names the machine, from any end but the machine that made it, is a
build passed on, and any other is a take of that build, whoever asked.
A machine's `taken` fact holds its last take alone, of either kind, so a
machine that has taken anything since a build failed its health there is
asked that build again by the next machine to prove it; and a take
refused before its trial, as by the floor or the key or for a build on
trial, leaves no `taken` fact, so such a machine is asked, and fetches,
again for each machine that proves the build. And one machine at a time
is each passing node's own rule. Across machines it holds where the
machines' names sort as their ages do, as names that end in when a
machine was made do: each machine dialled those made before it, so the
machine asked first is the oldest, which dialled none and passes to
none, and each machine after it finds that every machine it dialled has
the build. Where names sort otherwise, or once a take crosses from
either end, a machine that took the build and the machine that passed it
on ask the same machines at once. A machine passed the very build it has
on trial answers `on trial`, and its asker waits for how that trial ends
before it asks another, as it does of a machine that restarts; so two
machines passing a build on in one order keep one machine on trial of it
between them. Where what each has heard of the machines differs, or a
machine has another build on trial and refuses, two machines can still
be on trial of one build together. And a failed trial stops only a
machine that heard it as its answer or reads it in the `taken` fact: a
take since replaces that fact, and a machine out of reach of the one
that failed reads an older one. A failed fact has no age, is read of a
machine out of reach as of one in it, and is the word of the machine
whose link said it, whether or not a key proved that link. So a machine
that failed a build and never links again goes on ending that build's
passing at each machine that keeps its record, and a machine that links
to a worker machine can end a build's passing there by saying so, where
it can have nothing taken; the machine that made the machines still asks
each to take it.

A machine says its own no to passing by a mark: while
`links/mycelium.alone` stands beside the node's link as its proof ends,
the build is passed to no machine whatever its take asked, and the log
gives the mark as the reason, once and by which file, in place of the
take's. The mark is read then and only then: one laid while the build is
on trial holds, and one taken away later changes nothing, since a build
could go on only as its proof ends. A mark that is no file, or that
can't be looked at, holds too. The mark holds a build from going out of
the machine it stands on and nothing from coming in: a marked machine is
still asked by a machine beside it that passes a build on, and takes it
and restarts on it. So whoever holds a build back from machines that
pass one on marks each machine that takes it first, before its take.

A worker machine asks a machine beside it for a first take too, the
machine that made them asked nothing: `mycelium take MACHINE mycelium
PATH --onward MACHINE,MACHINE` at any machine's socket, the machine
asked among the machines named. The asking machine's node sends it only
so named, and the end of its link sends it only to a machine beside it:
a machine that declares itself a worker, as the asker does, and didn't
make the asker. The machine that made the asker takes it as a plain
take, which no mark holds, and so does any build from before a machine
held every take that names it (A Link, above), so of the machine
that made it, of one that declares itself no worker and of one that
declares nothing the asker hears `HERE asks MACHINE to take no build by
name: MACHINE made HERE` (or `declares itself no worker`, or `declares
nothing`)`, and a worker asks a build by name only of a room beside it,
which declares itself a worker as it does; ask at MACHINE itself, or at
a machine that declares itself no worker`. While either end has yet to
say what it is nothing is asked yet, and the asker hears `MACHINE has
yet to say what it declares, so whether it is a room beside HERE isn't
known and it is asked no build by name yet; ask again`, or `HERE's end
of its link to MACHINE has yet to say that HERE is a worker, as HERE's
node read that it is, so whether MACHINE is a room beside it isn't known
and MACHINE is asked no build by name yet; ask again`. Which take was
asked by name is the node's to say, which reads what its machine
declares at each ask, and the end never works it out: an end that takes
its machine for anything but a worker is behind its node, and asks
nothing until it has said so. The end sends it only over a link that
proved the machine asked, by its key or
by a line's dial, and only to an end that says `stays`, so one the brake
of the machine that made it can hold: of an older end the asker hears
`MACHINE's mycelium is too old to be asked a build by a room beside it:
it hands on no brake, so nothing but a hand at MACHINE could hold it
there`. And only to an end that says `brakes`, so one that holds such a
take whatever it has heard of its asker: of one older than that the
asker hears `MACHINE's end of its link with HERE is too old to be asked
a build by a room beside it: it doesn't say it holds every take that
names it as one passed on, so one it heard before it heard what HERE is
could pass its mark. Ask at MACHINE itself, or again once MACHINE's way
in starts a newer build and HERE dials it again`, where HERE dialled
this link: MACHINE's end is then a process of the build its way in
started as HERE dialled (above), which may be from before the build
MACHINE's node took, and only a dial starts another. Where MACHINE
dialled, its end is its node's own, and the refusal ends `or again once
MACHINE's node runs a newer build`. An end from after the hold and
before the word holds such a take and can't say so, which is why the
asker is told only that one could pass.
Of an end nothing proved it hears `HERE asks MACHINE, a room beside it,
to take no build: nothing proved it is MACHINE, neither the key this
link came in by nor this node's dial of a line of its SSH file`. In each
case nothing crosses. An older node refuses the take at its socket as a
worker's, and an older machine that is asked refuses it as one no node
passed on; a machine on a build between those and `brakes` asks it of
any end that says `stays`.
The machine asked takes it as a build passed on: held to the one key and
its floor, left where it is of the revision the machine runs, answered
as on trial where it is, and refused while the machine's mark stands. No
machine has proved such a build, so the first machine it restarts is its
proof, and it goes on from there only to the machines named. Every
machine such a take restarts is one its asker named.

What comes in
is held by a mark of its own: while `links/mycelium.stays` stands beside
a node's link, the machine takes no build a machine beside it passes on.
It is refused, `PATH is passed on and not taken: MARK stands, and keeps
MACHINE on the build it runs until its maker or its own socket asks one
of it`, which the
machine that passed it reads as any refusal before a trial and so asks
the next machine, and which this machine's log says as that take's end.
The mark is read before anything is fetched, so a machine that stays
looks at no build passed to it, and one lifted lets the next in. For a
build of mycelium it is read twice more, after each wait on nix, since
either may take minutes and whoever hears that a build is going round
may lay the mark in them. It is read when the build is fetched and
checked, before anything else is decided of it, where the refusal ends
`; nothing held the build before it was fetched`; and when nix holds the
build against its collection, just before the link is pointed, where it
ends `; nothing held the build before nix was asked to keep it` and
nix's roots are put back as they were, or the log says which couldn't
be, as of a take whose link can't be pointed. Either leaves the link as
it was and nothing
held for the build, and says only that the read before held nothing,
which is so of a mark that can't be looked at as of one laid. A mark
laid after the last read holds the next take and not this one, and the
node's log says so as it restarts: `mycelium: took PATH, and restarts on
it, though MARK stands, and keeps MACHINE on the build it runs until
its maker or its own socket asks one of it; the read before the link was
pointed found none, so
that holds the next build passed on and not this one`. A mark that is no
file, or that can't be looked at, holds as it does for the other, and is
said there in its own words. Two builds passed on are answered and not
refused, whatever the mark: the one the machine runs by its link
already, `took`, since nothing restarts for it, and the very build the
machine has on trial, which it says is `on trial` so that the machine
that passed it waits for how that ends. While any build is on trial
another passed on is refused by the trial, in the trial's words, before
the mark is read.

The mark holds what a machine beside passes on and nothing else, which
is less than keeping a machine on the build it runs. The node holds a
take by its word `passed` alone, so nothing asked of the machine without
it is held: a take of the machine that made it, one a session asks at
the machine's own socket, and one its follower asks by its timer (below)
are taken as ever, onward or not, and a build so taken and proved goes
out as its take asked, since only the first mark holds that. A link's
end keeps that word for every end a key proved but the machine it reads
for itself as having made this one (A Link, frame 21), and says it too
of a take that names this machine, so a take
that says either is held from any end but that machine, a worker machine
or not; one that says
neither, from an end that says it is no worker or says nothing of what
it is, is by name too and trusted as any keyed end is, and so is one
heard by an end that runs a build from before the
word. The hold is the running build's own as well: a node from before
the mark reads none, so a machine marked ahead of its take of a build
that knows the mark, or pointed back to one that doesn't, still takes
what is passed to it. Both marks stand in the node's own state: on a
worker machine, where the node runs as an account of its own whose state
no session's account may write, only that account or root lays one or
lifts it by hand; the second, `links/mycelium.stays`, the node itself
lays and lifts at the word of the machine that made it, as `"Stays"`
says above, so a machine is held without a login to it.

A machine follows the builds signed for it with `mycelium follow
--records DIR`, which a timer runs, so no session's turn and no hand
is in a machine's way to a build. `DIR` holds a record a kind,
`mycelium.json` and `harness.json`, each one JSON object of which the
follower reads `v`, which must be 1, `kind`, which must be the file's,
`sha`, the commit its writer says the build was made from, and
`path`, its store path; what else a record says is read past. The
folder must be one no other account can put something in place of:
its own and each above it writable by this account or root alone. A
record is a plain file of one name, no link to one, and its writer
lays it whole, staged beside it and renamed over it, so no run reads
half of one. A folder that isn't there, as one in memory is after a
start until its writer makes it again, and a record that is a link
or has a second name, each fail the run, saying which file and why. A
record is believed in nothing but the path it names, and its `sha` is
kept and printed as said, checked against nothing. A node takes a
path only as said above, so of mycelium a record written by the wrong
hand names at worst a build its node refuses; of the harness, whoever
writes the record chooses which path a key nix trusts signed every
machine following it takes, an older harness among them.
For each kind, mycelium before the harness, the follower does the
first of these that holds:

1. No record is there: nothing.
2. The node doesn't say which machine this is within five seconds:
   the run fails, but where what is kept says the node restarts on
   the build (5), which is nothing, and the run ends there.
3. The machine's `taken` fact says how a take of the path ended, no
   earlier than what is kept of it and other than it: that ending is
   kept and nothing is asked, so a take asked by hand is followed
   too, and is how a path that ended is tried again.
4. An ending is kept, `took`, `pointed back`, `unproved` or `let go`:
   nothing, each being the last word on a path until the node says a
   newer.
5. The node said `restarting`, or went before it answered a take of
   mycelium, less than thirty minutes ago: nothing, and the run ends
   there, the harness waiting for a later run. A run told a session
   asked for it (`--asked`) then ends 75.
6. The record names the build of mycelium this machine's node is
   started from, which is what the node's link names, or with no link
   the build the follower's own program runs from: nothing. A timer
   so starts the follower as the node is started.
7. It is a build of mycelium, and this machine's node took another
   less than an hour ago, by what is kept of the path before or by
   the machine's `taken` fact, the later: nothing, and nothing is
   kept, so the build is asked by the run after the hour is up. A
   build the node pointed back from holds none after it, and the
   harness is held by none. A run told a session asked for it
   (`--asked`) is not held so.
8. The last ask was refused or not answered, or its restart was never
   settled, less than a gap ago: nothing. The gap is a minute after
   the first ask of a path and doubles with each, to a day, counted
   from when the ask began.
9. Otherwise it keeps the ask, asks its own node `"Take"`, with
   `machine` this machine's name, and keeps the answer, so nothing is
   asked that couldn't first be kept. A node that answers
   `restarting`, or doesn't answer within ninety minutes, ends the
   run; one that goes before it answers a take of mycelium is kept as
   `restarting`.

It keeps a file a kind, `KIND.json` in `--kept DIR`, or in `followed`
under mycelium's own folder: one JSON line `{"kind", "sha", "path",
"asks", "ended", "why"?, "at"}`, where `asks` counts the asks of this
path, `ended` is an ending above, `restarting`, `refused`,
`unanswered` or `asked`, the last an ask whose answer was never kept,
and `at` is when, to the second. What is kept is one path a kind: a
record naming another path is kept from nothing, in its place, and
so is one naming the first again after. A kept file that can't be
read is nothing, and is kept over. It prints a line a
kind, `{"kind", "did", "sha"?, "path"?, "asks"?, "ended"?, "why"?}`,
`did` being `nothing`, `unread`, `settled` or `asked`, and ends 1
where a record couldn't be read, or an ask was refused or not
answered: how this run went, not where the machine stands, which
what is kept says. Given `--asked`, a run is one a session of this
machine asked for through its node's worker socket
([The Worker Socket](the-socket/the-worker-socket.md#the-worker-socket)).
It does as any run does, by the same record and the same rules, but
for two things: a build of mycelium is held by no take before it
(7); and where no line failed and it asked nothing of mycelium
because its node may still be starting on the build (5), it ends
75, so whoever ran it keeps the session's ask for its next run.
A run not given the word
never ends 75, and a `mycelium` from before this refuses the word as
one it doesn't know, so whoever runs the follower asks its help
whether it names the word before giving it. A run that stops
part-way, at a node that doesn't
say which machine this is (2) or at something it can't keep, prints
the line of each kind before, and of the kind it stopped on where
its node was asked a take, answered or not, then says why it stopped
and ends 1. A run that stopped or failed ends 1 whether or not
anything still reads its lines.

The records come to a machine by `mycelium records --from REMOTE
--branch NAME --into DIR`, which a timer runs beside the follower's,
so nothing stands between whoever builds and a machine but the remote
the builds are made from: no machine that must be awake to hand a
record on. The builder publishes a kind's record as a file at the tip
of a branch of its own on that remote, `mycelium.json` and
`harness.json`, once the build a record names is signed and where
machines fetch builds. A run fetches the branch's tip with git,
without its history, into a store made anew each run under mycelium's
own folder, refused where another account could have put a store
there, so what a branch any hand could push makes a machine keep
is one commit's files until the next run; and, given `--line NAME`,
that branch of the same remote into a store beside it, kept from run
to run and removed where a fetch into it fails, so the next run makes
it anew. Each fetch has two minutes and asks no password of a
terminal; git is asked to end, then killed two seconds on. A branch
that isn't fetched ends the run badly, saying what git called fatal
or an error, after the line before it where that is no warning or
hint, else its last words, and naming the remote without the name
and password a URL carries; nothing a run before fetched is read.
One run at a time holds the stores: a second waits two
seconds for them, then ends 1, saying so.

Given `--signers FILE`, a run lays nothing from a tip none of the
signers `FILE` names signed: it ends 1 before it reads a record or
fetches the line, printing no line, and what is laid stays. `FILE`
names a signer a line as ssh names those allowed, `PRINCIPAL KEYTYPE
KEY`, and the tip is held to it as `git verify-commit` holds a
commit, by the first `ssh-keygen` an account may run that a folder
the run's `PATH` names whole holds, whatever the account's own git
is told of a program or of trust: the commit itself is signed with
an ssh key the file names, fully trusted, and signed no other way
besides. A tip that carries a signature of
another kind, alone or beside ssh's, in the header git reads or the
one a store naming commits the other way would, is signed by no
signer, since git would hold it to keys the account's own keyrings
hold. The run says the tip is signed by no signer the file names
and what git said of it; where it couldn't tell, it says the tip
isn't held to the signers, which is no word on the tip, and ends 1
the same: with no such `ssh-keygen` on its `PATH`, which it says
before it fetches anything, or a git that didn't answer. An
`ssh-keygen` that runs and can't check, as one too old to, is still
said as a tip no signer signed.

The file is judged and read before anything is fetched, once, and
the tip is held to what it held then, kept as `signers` beside the
stores, whatever its name is by the time the tip is fetched. It is
one to go by only where it is a plain file of this account's or of
root's that this account reads and no group and no other may write,
in a folder of theirs this account may list that none may write in
either, or one that lets only a name's owner move it. The way to
that folder is held as the way to the mesh's own is: through folders
no group and no other writes in, whoever owns them. A link is
followed, eight at most, where the same holds of the folder it is
in, since a system lays its own files as links, and a file of
several names is read. Any other file is no file of signers, which
the run says with the name another account could move or write, of
the way to its folder the folder at fault, and ends 1 with nothing
fetched.

The check is as good as the key and what else it signs. It holds
the tip alone, to any commit a named key signed: so the builder
signs records with a key no other hand that pushes to the remote
holds, and signs nothing else with it, or a commit signed for
another end that holds a file of a record's name could be pushed as
the tip. A hand that pushes may still put back a tip its builder
signed before, which lays an older record: a node refuses a build
older than the one it runs, of either kind, so that takes no
machine back. And it says nothing of whether `path` is the build of
`sha`, which is the node's to judge by the build's own signature.

A machine given `--signers` lays nothing new from the first tip no
named key signed, and the only sign of it is its runs ending 1. So
the file names a builder's key on every machine before the builder
signs with it, a new key beside the old, which several lines allow,
and the old line goes once no tip signed by it is to be laid.

For each kind, mycelium before the harness, a run does the first of
these that holds:

1. The tip holds no file of the kind's name: nothing, and what is
   laid in `DIR` stays, so a branch that loses a record takes no
   machine off the build it follows.
2. The tip holds the name as other than a plain file, a link, a
   folder or a program, or as more than 64 KiB, or the follower
   wouldn't read it as the kind's record (its `v`, `kind`, `sha` and
   `path` as above): it is unread, and what is laid stays.
3. The record is mycelium's, the run is given `--line NAME`, and its
   `sha` isn't the whole name of a commit on the branch `NAME` of
   the same remote as this run fetched it: it is refused, and what
   is laid stays. The branch of records may be one any hand that
   pushes to the remote could move; this holds a record of mycelium
   to commits the line the builds are made from holds, and no more:
   it says nothing of who published it, which `--signers` does, nor
   that `path` is that commit's build, and a harness's record names
   a commit of another remote, so it is held to none.
4. What is laid in `DIR` is the same, byte for byte: nothing.
5. Otherwise it lays the record whole in `DIR` as the follower reads
   one, making `DIR` where it isn't there as its account's alone.

It prints a line a kind, `{"kind", "did", "sha"?, "path"?, "why"?}`,
`did` being `nothing`, `unread`, `refused`, `same` or `laid`, and
ends 1 where a record was unread or refused, whether or not anything
still reads its lines. Where the machine itself couldn't tell or lay
a kind's record, a store of its own that doesn't answer or a folder
it can't write, it prints no line of that kind, which is no word on
the record: it says why after the lines of the others, naming the
folder, and ends 1. What a node takes of a path laid is the node's
to judge, as said above.

`"Run"` runs `command` on the machine placement chooses for `work`,
never on one made for it, in `folder` as for `"Start"`, through the
person's login shell there without a terminal (the person's run sent
to a worker machine as an agent's, through `/bin/sh -c`, reading no
profile and with no folder of that home, nor one its user could write,
on its path, though only folders are judged, never the entries in one or
where an entry's link leads), its kit's tools first on its path as for
`"Start"`, and with nothing on its input. This machine runs it as the
node's own; another, through the link reaching it, as A Link says.
The node judges who asks, as `by`, `"Person"` or `{"Agent": kind}`:
an agent, in the strictest fence the presences of its process and its
forebears say, and in a strict one where it can't tell; an agent too
where its process runs as one of the machine's agents, may gain no
privileges the node may or can't be read to say whether it may, or
sees other mounts; else the person. Of an asker wholly gone before
the node asks its kernel who it was, a Mac's kernel names no process
where Linux still names one: the node can't tell such an asker, so
it is judged a strictly fenced agent and never looser, and what it
asked begins only where that agent's would.

Which session asks, the session whose work trees a run may stand
in, and the fence and the hold of a session to be carried are each
read off this machine's processes by a look on a thread of the
node's own, and such a look may never answer, as of a folder on a
disk that stopped answering. An ask waits ten seconds for its look,
a place for it and its answer both, and is refused then, as `` who
asks couldn't be told: the look tern takes at its sessions'
processes gave no answer within 10 s and is waited for no longer;
asking again works once such a look answers, which is for whoever
keeps tern to bring about, as no call of a session's does: a
session that meets this tells its orchestrator, as a finding ``.
No more than eight looks are out at
once, and one given up on, by an ask that waited its ten seconds or
by one let go sooner as its asker hung up, keeps its place and its
thread until it answers. An ask to which no place comes within its
ten seconds, since no look answered or each place one gave back
went to an ask ahead, is refused as `` who asks couldn't be told:
tern had 8 looks at its sessions' processes out, its most at once,
and no place among them came to this ask within 10 s; asking again
works once such a look answers, which is for whoever keeps tern to
bring about, as no call of a session's does: a session that meets
this tells its orchestrator, as a finding ``; and once all eight
are kept by
looks given up on, an ask is refused at once, as `` who asks
couldn't be told: none of the 8 looks tern takes at once at its
sessions' processes has answered, each given up on, so it begins no
more until one does; asking again works once such a look answers,
which is for whoever keeps tern to bring about, as no call of a
session's does: a session that meets this tells its orchestrator,
as a finding ``. Each opens on what
was asked: `who asks`, or `the fence it runs in` of a session to be
carried. The node asks no look again; whoever was refused does.
The look the node keeps taking at the fences its sessions show goes
by the same eight and begins no second while its last was given up
on and has not answered, so it keeps one place at the most and the
fences it saw before stand. The look the person's carry takes at
the process of the session it carries (A Held Session) goes by the
same eight too, is waited for five seconds and no longer, and
begins no second for a session while the last for it was given up
on and has not answered; refused a look, that carry is not
refused: it goes on with its proof failed, as past its five
seconds, and the log's line of that carry says why in the words
an ask refused a look is told, ending at why: nobody asked for the
line, so it says nothing of when asking again works. The log says
the first look given up
on, that all eight are, and, at the first look begun once none is
out, that all have answered. It counts the asks to which no place
came, saying the first and then each doubling of the count, as
`` tern turned an ask away for want of a place among the 8 looks it
takes at once at its sessions' processes, 4 since it began: the log
says so again each time that count doubles ``.

A node
started with `--unattended`, as one may be
where the person reaches it only over a link, takes no asker for the
person: one it would tell as the person is a strictly fenced agent
there, since its node runs as fenced as the agents beside it and
nothing else would tell them apart. That holds for every word the node
takes only from the person, a steer claiming the person and their own
login's acts too, and for a link's end run there, so a run another
machine asked is refused, saying so, and so is a carry the person asks
of it from another machine, since the link's end claims the person on
their behalf. A `Steer` and a carry's `Takes` each have a `proven`,
left out unless true, for the word that is to change that: what a
link's end says of the tell and the takes of a carry it runs for the
person, where its link's key proved the other end the machine that
made this one and that machine's node said it checked the person
asked. The end says it of no other carry: a machine beside this one is
refused the carry whole unless its hello says `releases` and that
word stands, which it doesn't where the record names another machine
(A Shared Quest, above), as is the far end of a line this node
dialled, and any other machine a key proved carries with no such
word, as before, a machine beside this one whose `releases` stands
among them. The machine that made this one is
the one its `made-by` record names (A Shared Quest, above), so a
record that can't be read, or that names none, lets the end say it
of no carry; and where this machine kept none as a machine beside it
first said `releases` over its own key, that machine is the one kept
and its carry the one said so, which writing the record as the
machine is made closes. The starts a carry asks after say nothing
of it.
A node where no person works takes a `Steer` so marked as the
person's only where it is a carry said to be the person's, holding
its `act`, `to` and `from` and no more, its asker is the end of a
link, as the start of a machine beside it is told one (above), and its
own sessions run as an account of their own, so none of them opens its
socket to say the mark. And only a carry home: one bound for the
machine its `made-by` record names, where that machine says a
person works there. A worker machine reads a machine beside it as a
machine of the person's own, and every node says what it will of who
works at it, so no other word tells a worker machine which machine is
home; a session carried to a worker machine isn't shown to start there,
so a carry bound for one is refused in the tell, where the look before
it may have passed. Such a carry is told only to a session on that
machine, and kept as the person's carry; the log says that it was told
on a link's word, or that it was taken so and not told. The mark is the
request's own, so one inside what is said is none, and an agent's
own process that says it is refused as one that doesn't; each such
refusal says whether the ask came marked, and which of these its
mark missed. Where a person works the mark changes nothing, a
link's end reading as the person's own login there. Such a node
takes the arrival of a carry home as the person's too, by the same
clauses: its asker the end of a link, its own sessions an account
of their own, and the arrival bound for the machine its `made-by`
record names, where that machine says a person works there. The
arrival is word for word the start a carry nobody ordered asks of
a session leaving this machine, or of its quest's own trees, apart
from the fence this node reads for it and the name it is asked
once under, so no other work rides on the word. A `Start` says no
mark, so it is taken only where the newest carry this node kept of
that session is the person's, told from here to that machine in
that quest within the hour, which such a node keeps only of a tell
it took on a link's word; a quest's own trees are held to the
newest such carry of any of its sessions. The log says each start
so taken. A `Takes` says the mark itself, one said `ordered`
reading as unmarked, and promises no more than the start after it
is given: it is taken only where such a line is kept already or
the tell between them would keep it. A carry tells each session
there whose presence names its quest, by its address, and a tell
keeps one line: of the first session by that address, running or
parked there, that one quest's record holds, in that record's
quest. So a session no quest's record holds, or held in another
quest's, or the second by one address, is looked at, told and
started as an agent's, and refused before any session is told
where home's strict fence holds none. Every other take and start
there is judged as its asker's, a strictly fenced agent's. So a
session carried home arrives in the fence it ran in, where home
keeps the fence an arrival declares, and no longer strictly
fenced, which it would have stayed wherever it ran after, since no
node lowers the fence it kept of a session. It declares the agent
fence at least, whatever its presence claims: no session ran
looser where no person works. The word is as good as the `made-by`
record, and one marked as kept on an end's first word
(`said-made-by`, A Shared Quest) names no home, so such a node is
run on a made machine only where that machine's making wrote it. A
request written without it reads as before, by a node built before it
too, and such a node reads one that says it as one that doesn't.
That a node is unattended is a flag on its command line rather than
a word declared, since a file can fail to be read, and its node says
it to its realm as its machine's `attended`.
No machine's node is started so yet, a worker machine's among them.
A worker machine, a machine made from a basin, is one by one of
three words
([The Worker Socket](the-socket/the-worker-socket.md#the-worker-socket)). This flag is the first
of them, and tells no worker machine while none is started with it;
a worker machine as it runs is told by the record its node reads of
the machine that made it, where it declares itself a worker. So at a
worker machine's own socket the end of the link its maker dialled, a
process of the
node's own account that nothing marks an agent's, is judged the
person as any such asker is, and what keeps an agent from being
judged so there is that its sessions run as an account of their
own, which can't open that socket. A relay to a worker machine is
weighed by that record, flag or no flag: every relay but its maker's
is taken as an agent's ([A Link](a-link.md#a-link)). What else these
pages say of a
node where no person works, of who is judged at its own socket and
of a lend kept through a start, holds of a worker machine only once
its node is started so. A
`by` the request says only makes it stricter, and an agent runs
fenced at least. An agent's run goes only where an ordered carry could
land it (A Node Tells a Session to Carry Itself): placement is
offered only
this machine and those, each other one missed as `looser-ground`,
`never`, saying why, which no `tolerates` lifts. Nor is it offered a
machine whose launcher for its fence would refuse it: this one where
its own launcher, as below, refuses it, and another where the fence it
last said names no `runs`, a `runs` saying `--shared-tree`, or one
not ending with `--`, each missed as `runs-nothing`, `never`, saying
why. That key so covers any reason a launcher refuses, a declaration
not sealed or a program missing or outside the store among them; this
machine logs each refusal of its own. A machine whose node is too old
to say its `runs` says none, so it is refused so until it is upgraded.
A `"Place"` an agent asks is judged the same way, as a run, so where
it is told the work would go is where the work may run. An agent's
start placed (`"PlaceToStart"`, `"Start"`) is held to `runs` too,
missed as `runs-nothing`, so it starts only where that fence runs a
command: on Linux its session runs in pi's own fence rather than that
launcher, but a machine declaring none would run it looser than its
asker. Since a Mac whose node doesn't say `fences_held` is refused
too, as below, an agent's session that ran on such a Mac isn't brought
back there after a restart, as its start is pinned to that machine,
and an agent's start on one that names no machine goes to one that
runs its fence. One that ran on a Mac whose node says `fences_held` is
brought back there within the launcher of the fence its start is
judged in. There it begins in its home where its
folder isn't, unless it asks `"strict"`, or it is told what a machine
made for it would cost. The node placing a start judges it, and sends
the fence it judged as the start's `fence`, so a machine stops taking
these starts only
once every node that may place on it judges so. Only placement is held
so: an agent's session already held on a Mac wakes there as before,
outside any fence, until it ends or the Mac boots again. A Mac's
holder starts a held session outside its fence even where the Mac
declares `runs`, unless its node says `fences_held`, so an agent's
start is refused every machine whose facts say `system` `macos` and
no `fences_held`, missed as `lifts-fence`, `never`, and its refusal
says so, nor is a Mac made of an offer for one; an agent's run there
still goes through its launcher. A Mac whose `declared` says
`pi_fences_itself` starts the agent's own program outside that
launcher whatever its node says, told its fence (`fences_held`,
above), and pi lifts the agent fence on a Mac. So a start an agent
asks in the agent fence is refused that Mac in the same words, and
missed the same way, where pi itself would begin it: a start of
the agent's program named bare, of a sprout's own command or of a
carried session's arrival, and a placed one that names no program
(`"PlaceToStart"`), which is judged as a start of the agent's
program. Such a Mac is refused such a start whether or not its
sessions run as an account of their own. Any other program an
agent holds in the agent fence, and every start held strictly
fenced, is placed there as on any Mac whose node says
`fences_held`. A Mac whose node says `fences_held` is
otherwise judged as any machine is, and starts an agent's held
session, its
first start and each after a park, within the launcher of the fence it
was placed in, outside the login shell, so the profile runs fenced too,
as a run does; it refuses the start where that launcher is refused. A
node sending a start to another machine says that fence as the start's
`fence`, raised to it where looser. A node taking a start relayed from
an end it judges an agent's raises its judgement by that `fence`, as
any declaration only raises, and a Mac's node taking one relayed as the
person's starts it within that `fence`'s launcher. A start bringing a
session carried from this machine back declares at least the fence
that session ran in here: the fence its carry was judged by, kept with
the carry as `fence`, as an ordered carry's and the person's are, or
remembered by the node while it runs where the person's carry kept
no line, raised to what the session was seen in or claims since. It
is strict where no fence was kept or remembered and the session is
gone, as after a line that says none, so a carry run by an asker in
a looser fence never starts it looser. Its line in the book keeps
that raised `fence` as `declared`.
Only an
agent shown unfenced is let through to a Mac whose node doesn't say
`fences_held`, screened then as a run is: its start
declares nothing strict, every session claiming it says it runs
unfenced and was never seen stricter, and the kernel shows it so, from
the asker's own process (no `no_new_privs` the node lacks, and the
node's own mounts) and from each of those sessions, a hosted one's
record read only from the harness's own state. Anything that can't be
read refuses, as on a Mac itself, and each start let through is told
in the node's log with who asked, their quests, what it declared, its
folder and its program. A carry to a Mac whose node doesn't say
`fences_held` is refused before any session ends: one ordered,
unless the session claims and has shown no fence and was never seen
stricter, and the Mac's `none` fence is still judged as firm as
here; one a node makes to ease itself, always, since the node asks
its start in the agent fence at the least. A carry to a Mac whose
`declared` says `pi_fences_itself` is refused too, before any
session ends, where the start that brings the session back is
judged in the agent fence: a carry ordered of a session in that
fence, and one a node makes to ease itself of a session in that
fence or in none.
The person's start is
relayed as theirs, but a machine no person works at, or one where the
link's end can't be named, judges it an agent's, unless that machine is
a worker that keeps which one made it and its link's end says that one
relayed it ([A Link](a-link.md#a-link), frame 8), so there it needs that
machine's launcher too, and a refusal of any start judged so says it
was, and why. A machine made from a basin keeps which one made it,
so it takes the person's start as theirs from that machine alone
and as an agent's from any other, a person working on it or not,
and an offer is screened for `runs` only for an agent's start, so the
person's start may yet be refused on a machine made and paid for it
where another machine than its maker relays it.
An agent's run that placement sends to another machine carries its
command, and what it is fed, off the machine its session runs on,
so it is put first to the one judge of what leaves a machine (The
Daemon Interface, `EntriesAs`), by the road `run`: asked of the
session the node proved asks it, on a machine nothing made, for a
machine that is none of the person's own, as a carry is (Carrying
a Quest). A session shown to be the realm's work has its run sent
on; any other, and an agent no session is proved of, is refused
before anything is said to a link, as `MACHINE sends TO no run of
this session: its node finds it on no hypha its realm shares, so
its words stay: run it on MACHINE instead`, one line for every
reason, 219 characters at machines' names of 34, the reason kept
as a line of the day's file in the folder `leaves`. The person's
own run, one another machine asked, one that names an act and any
run on a machine made to work are asked nothing; so the judge is
asked of no run a worker machine's session asks through the machine
that made it, nor of what an act's asker says with it.
An agent's run naming no machine that every machine refuses, this one
for its launcher, is told this one's reason and then every other's; one
a link carried here is told this machine by name, not as here. Each
machine so refused still counts for what the person's lasting machines
reach, and a placement's record keeps it as `refused`, so a replay
refuses it too. There it runs as its fence's declared `runs`, then the
login shell, then `command`; a machine declaring no `runs` for it
refuses it, as does one whose
`runs` doesn't end with `--`, so nothing `command` says is read as
`runs`' own options. `runs` saying `--shared-tree`, or a shortening
of it, as a word of its own refuses every run, so pi-fence refuses a
run started in a work tree its asker doesn't hold. Only the node says
it, before the `--`, and only for an agent's run another machine
asked, whose folder, opened and named as the kernel names the open
folder, lies in a work tree the work broker records sessions as
holding, wherever the broker cut it, where pi's own record of every
one of them here says it works a quest whose ledger names the asking
machine. A ledger names a machine once it has said what it holds of
the quest, and goes on naming it until this machine stops sharing
the quest. A worker is heard only of the quests it was given or
began, so it names itself in no other ledger, while any other
machine's word is taken as the person's. Nothing a share carries
in, a README's sessions or trees among it, binds a tree to a quest,
and a quest shared only as one above another spares none. The run
starts in the folder opened, not by its path again, so a link
swapped since leads it nowhere else, and the record of runs keeps
that folder as `entered` and the quests as a list, `spared`. Any
other agent's run from another machine starting in a work tree, or
in a folder the node can't open, or its account may not enter, or of
which that can't be asked, is refused, saying why there and in the
node's log, and runs nothing.
The folder is opened by its path alone, which asks nothing of the folder
itself, and once open it is asked whether the node's account may enter
it, as a worker machine's node may enter its worker's home and may not
read it; a Mac's node opens it to read, running as the person, in whose
home a run naming no folder begins. The broker's records and pi's are
read under the node's own state home, or under the folder the node
is told its sessions' harness keeps its state in, by
`--harness-state` or by `MYCELIUM_HARNESS_STATE` in its unit, since
a worker machine's node runs as one account and its sessions as
another. Told a folder, the node reads the work trees, their
records and pi's records of its sessions' quests there and none of
the three under its own state home, so a
folder may be told only on
a machine whose node's own account holds no work tree of a session;
among what the node still reads under its own homes are pi's hosts'
records, its marks of parked sessions, its logs and, where no flag
of the node names them elsewhere, the sessions' steer inboxes and
the mesh's folders. Records under a folder told are that other
account's to write, a fenced session of it
among them, so by them a run another machine's agent asks is
refused and none is spared: one in a tree whose quests are all
shared with its asker is judged as in no work tree. They are no
boundary against the account that writes the records, which may
write them anew or remove them. A record there makes a work tree
only of a folder owned by the account that owns the folder the
records lie in, and the root the trees are cut under makes one
only of a folder owned by the account that owns that root, whoever
owns the folder told. The folder the records lie in, the root and
the folder of pi's records are each opened once at each run, with
no link followed at its name, and what is asked or read of one is
asked or read of the folder opened: its owner and mode, its list,
and each record or tree in it by its one name, with no link
followed there. The folders above the three are followed by name
at that one opening. Where the records' folder as opened is one
its group or anyone may write, no record names anything; where the
root is, it binds no tree; where the folder of pi's records is, or
an account other than the one that owns the records' folder owns
it, no session's quest is read: what lies there is no one
account's word. On Linux a list of others who may write shows in
the group's bits; a Mac's is not read. The tree a record names by
a path whole from the root is opened by that path without
following a link at its last name, so a link is never bound,
whoever owns what it points at, and a record's tree is the folder
that was opened to ask, by the path it has then; a path not whole
from the root names nothing. A holder whose id is no plain name,
or is longer than 128 bytes, is no holder, one named twice is one,
and a quest that is no quest's id is none. Each record there is
opened without waiting, asked its length as opened and read no
further than 1 MiB; one that says it holds more, or opens as no
plain file, is not read, and one that fails any of these names
nothing. One naming more than 64 sessions names its tree and no
session. The records' folder may list 16384 names and hold 8192
records, and its records 16 MiB together: past any of the three no
record names anything for that run, the node having read 16 MiB
and a byte of them at most by then, every byte read counting
whether or not its record is kept. Where the records are there and
unread so, or their folder is not believed, a run in a tree the node
finds under the root is refused, and any other is judged as in no
work tree. Pi's records of the sessions holding one tree are read
where 64 hold it at most, each once. A refusal by such records names
the folder as its asker did and never the tree, whose name is its
account's to choose: it opens `ASKER asked to run in FOLDER, which
lies in a work tree` and goes on as any other, says eight ids of a
kind at most and then how many more there are, and where a ledger is
unread ends `No run ASKER asks is let into that work tree until
then` before who is told. Three say what the node did not read, each
ending on who is told. Where the records are unread, or the tree's
own names more than 64 sessions, or no record read names a holder of
the tree and one there named nothing by its own fault, as it may be
the tree's, it goes on `whose records MACHINE's node does not read,
so who holds it isn't known. What mends it is MACHINE's node reading
those records again, which is for whoever keeps MACHINE to bring
about. No run ASKER asks is let into that work tree until then`.
Where pi's folder is not believed, `held by IDS, whose quests
MACHINE's node does not read, pi's records of its sessions not being
believed there`, mended and ended as the first. Where more than 64
sessions hold the tree, `held by IDS, more sessions than the 64
whose quests MACHINE's node reads as it judges one run, so what
quest each works isn't known. No run ASKER asks is let into that
work tree while so many hold it`. The node's log is told, once an
hour while a judging finds it so, of each reason no record names
anything, `MACHINE's node reads no record of a work tree under
RECORDS: REASON. While that holds, a run another machine's agent
asks in a tree the node can find under ROOT is refused, and any
other is judged as in no work tree. That is for whoever keeps
MACHINE to mend`; of a root that binds no tree, `MACHINE's node
finds no work tree by ROOT: REASON. While that holds, a run another
machine's agent asks is found in a work tree only where a record
names it. That is for whoever keeps MACHINE to mend`; of pi's
records unread, `MACHINE's node reads no session's hypha under
SESSIONS: REASON. While that holds, each session holding a work tree
reads as working no hypha, and a run another machine's agent asks in
such a tree is refused. That is for whoever keeps MACHINE to mend`;
and, for each bound a listing is past half of, `RECORDS, where
MACHINE's node reads the records of work trees, holds more than half
of what the node reads there (N of M records). Past M it reads none,
and a run another machine's agent asks in a work tree under ROOT is
refused. That is for whoever keeps MACHINE to mend`, the count being
of records, of names or of MiB, each said in its own hour. A folder
that doesn't open gives the reason `it can't be opened: ERROR`, or,
where what stands at its name is no folder, as a link there is to an
opening that follows none, `it can't be opened with no link followed
at its name: ERROR`, or, where a name between the folder told and it
is no folder, `it can't be opened: a name above it is no folder`;
one not there is no fault and is said nowhere, nor is one under a
folder told that is itself no folder, which the node said as it was
made. A record there and unread, the node's own or another
account's, is said by its name, `MACHINE's node can't read the
record NAME of a work tree under RECORDS: FAULT. Until it is read it
names no tree and no session holding one. That is for whoever keeps
MACHINE to mend`, or, of one naming more than 64 sessions, `Until it
names fewer, a run another machine's agent asks in its tree is
refused` in that sentence's place: eight names an hour at most, each
once an hour, and then once an hour that there are more, the names
said next beginning past the last one told and going on from the
first, so each of a set that stands is named in its turn. The names
are said once a listing is over. The line the log is told of a
ledger unread names the folder as its asker did too. A judging waits
for as long as the disk does, holds one thread of the node's pool
for reads meanwhile, and its asker hears nothing until then; how
many judgings a node runs at once is not bounded. A run asked at the
node's own socket is named no quest by pi's records there: `pi's
record of "ID" is another account's to write, where MACHINE's node
is told its sessions' harness keeps its state, so it names the run
no quest`, and the run keeps the node's temporary folder, which its
record and the node's log say with that reason, as of any run pi
keeps no quest for. A node told a folder whole from the root opens
the three and lists and reads the records as it is made, as a
judging does, and says then each line above that a judging would of
the folders and of a record unread. It opens no tree a record names
then, so no path one names keeps a node from starting, and a record
naming more than 64 sessions is said by the first judging. Where the
records are read so, or their folder is not there yet, it says once
`MACHINE's node is told FOLDER as where its sessions' harness keeps
its state, and judges a run another machine's agent asks by the work
trees recorded there`. A name told that isn't whole from the root is
said in the node's log, and the node reads its own state home. A
folder told that isn't there is said there once: until a folder is
there every run another machine's agent asks is judged as in no work
tree. A records' folder taken away once the node has started is said
nowhere, and reads as one no tree was cut in yet. A run another
machine says the person asked goes as the person, in no fence, so no
tree is judged for it. A run a client here says another machine
asked is refused, and logged, where the client is an agent's, as for
`by`, since only the node's link to that machine says so. A run is
told no `PI_SESSION_ID` but the session that asks it, where its
process owns that session alone, as the kernel and pi's records
prove it, since pi-fence grants the work trees that session holds.
Alone counts every session claimed there, proved or not, and every
one its host's record lists. A pi host's sessions share its process,
so one of them is proved instead by the pi-spawner its command runs
below, where the host said that spawner serves it (A Hosted
Session's Spawner). Otherwise the sessions of a host holding more
than one, the person's, one a host holds on a Mac, where no host's
record is read, and one asked from another machine are told none. A
session no host holds on a Mac is proved by what the machine's tools
list (A Node Tells a Session to Carry Itself). An agent's run is
told the
`tmp` folder of its quest's scratch as its `TMPDIR`, made where it
isn't yet, since pi-fence grants the scratch of the one quest that
names, as it does a session's of that quest. A run naming no
`folder` begins in that folder rather than home, which a strict
fence refuses. Its quest is
that of the session proved to ask it, as pi's record of that
session says, never its presence, which the session's own process
writes. A run asked from another machine keeps the `"quest"` its
node said, taken only where that quest's ledger here names the
asking machine among those sharing it, neither aside nor only above
another, as for a shared quest's tree. That ledger names any
linked machine that has once asked for a file of the quest, so it
says which machines take part, not which are allowed. An agent's run
asked from another machine that names no `folder`, and no quest or
one that isn't taken so, is told instead the `tmp` of a scratch this
node keeps for the asking machine alone,
`<scratch>/beside.<machine>/tmp`, a name no quest's id is, made as a
quest's is, and begins there: it runs for no quest, and the one it
named is its asker's own word, kept in its record as `"names"`. The
home it began in before is one no fence lets a command take as its
own, so it ended 126 having run nothing. One that runs the agent's
own program is told no such scratch, and begins at home as its
launcher expects. One a client
here says is cleared, since only a node says it. Each folder below
the scratch is made and opened without following a link, so the node
makes nothing through a link; the path is what the run is told, and
a session of that quest may still change it before the run reads
it. Each is made for the node's account alone. Where the folder
above one is kept for its owner and its group whole and for no
other, handing that group down (mode `2770` and no other), as a
machine whose launcher runs a command as another account keeps its
scratch for the two, the node keeps the one below the same, so the
launcher's account enters it: only one the node's account owns that
is of that group, where that account is of the group itself,
whenever it was made and however it was kept before, and by the
folder it opened, never by its path. The mode is read back once set:
one the kernel didn't keep whole, as it keeps one set by an account it
doesn't count of the group, dropping the bit that hands the group down
with no word, and one that can't be read back at all, is put back, the
put-back read back too, and refused, naming the folder refused, the
quest's own or its `tmp`, and saying how it was set, how it was kept
and how it is left, which is the mode read and never how it should
stand; where it can't be read again, it says whether the put-back was
taken. A run from a machine beside this one, which begins nowhere else,
is refused with those words; an agent's own run keeps the node's
`TMPDIR`, as for any scratch it can't be given, and the node logs why
once; a person's run is told no scratch of a quest, so no folder is made
or opened for it. A node run as root that isn't of
the group leaves a folder as it is, though the kernel would keep the
bit for it. The node reads no access list: a folder made below one
that keeps a default list, whichever account of the group laid it,
takes its entries, shut by the mode the node made it with, and keeping
it so lets in whoever that list names. The `tmp` is kept so only where
it holds nothing, as one the node made does: an account of the group
may rename what a shared quest's folder holds, so another of the
node's own closed folders can stand at that name, and what one holds
stays the node's alone. A folder another account owns,
one of another group, and one below a folder kept any other way, a
wider one among them, are left as they are, nothing is logged of
it, and a launcher that can't enter what was left is refused as
before. A proved session pi keeps no quest for, a quest no folder may be
named by or not shared so, a machine keeping no scratch, or a folder
that is a link leaves the run the node's own `TMPDIR`, as does the
person's run, and the node logs why once. The node takes `runs`
only from a declaration reached through folders and links root owns
and no one else may write, each followed as written, with any part
within the Nix store taken as the store's, and only where its first
word is in the Nix store; a link the account owns, even one into the
store, seals nothing. The person's run goes through no launcher
where the machine's sessions run as its node's own account, and so
as the person. Where the node is given a worker account other than
its own (`--worker-uid`, The Worker Socket), its own account is no
session's, so the person's run goes through the `runs` the machine
declares for its unfenced sessions (`fence.none`), taken as any
fence's are, which run it as that account with no fence about it. It
reads that account's home as an agent's `"Run"` there does, is
refused a folder that account can't enter in the same words, and
goes through the shell that reads no profile, as the person's run
sent to a worker machine as an agent's does, since its sessions
write that home. Where the machine declares no such words, or words
that aren't taken, the run is refused, nothing run, rather than run
as the node's account: `` tern runs the person's command only as its
sessions' account, and declares no way to run it as its unfenced
sessions run, so nothing ran; ask it from a session there, and say
the lack here as a finding ``; the log says once why the words
weren't taken. A node from before this runs it as its own account.
Once it
runs, the node answers `{"Running": {"machine"}}`, then a `Ran` a line:
`{"Out": base64}` and `{"Err": base64}` as it writes them, at most 64
KiB each, then `{"Exited": code}`, 128 and the signal where one ended
it, or `{"Failed": why}`. Each line is written before the next is
taken, so a client that reads slowly slows the run. A client that hangs
up stops it: its process group is sent the terminate signal, then the
kill signal if any of it still runs 10 seconds on. A node asked to
stop while it tells of a run stops it too, and writes its client one
last line first, `{"Failed": why}`, since the node's process ends
with its stop and the connection with it: `<machine>'s node is
stopping, so it says no more of this run and stops it. What came so
far is all that was told: run it again once the node answers`, the
machine the one whose node stops. An ask of a run laid before, to
end it or not, is written instead that the stop ends nothing of the
run, and to ask again. A laying not yet answered its one line, which
may be laid or not and whose name that line alone says, is written
that it is stopped unless it was laid, and to lay it again under the
same `--word`, which lays no second; with none it may run twice.
A run not yet answered `"Running"` is refused in the same
words, an `Err`, and placed no further.
The stop is weighed ahead of what the run says next: what the run
had said and its client was not yet written is let go, but for a
run whose own end is among it, which is written as it ended.
The stop says so as it begins, takes no more clients, ends its links,
writes its ledgers and puts away what it saw of machines out of
reach, and then waits for those lines to be written, until five
seconds from its word at the most, past which a
client that reads nothing is written none;
a node killed outright writes none either, and its client reads
only the end of its connection. Each machine a run
crosses keeps it in `runs.jsonl` in mycelium's folder, and logs each
line: `{"run", "at", "by", "sessions", "from", "on", "folder",
"command", "spared", "untold", "asked_by", "asked_on", "quest",
"names", "temporary", "untemporary", "commit"}` as it starts, `"spared"`
only where the node spared it a shared quest's tree, `"untold"`, why,
only where an agent's run asked here was proved no session,
`"quest"` only where it runs for one, `"names"` the quest its asker
named where it runs for none, `"temporary"` the folder it
was told as its `TMPDIR`, only on the machine running it, and
`"untemporary"`, why, where that folder was refused there or no
quest was proved for the session asking here, and `"asked_by"`
only where the person's run was sent to a worker machine as an agent's,
and `"asked_on"` only on a machine a run or an act was handed on to
for another: `"from"` is the machine this node's link proved it came
from, and `"asked_on"` is that machine's word of the worker it handed
it on for, kept only in a machine's name's shape and proved by
nothing here. A node says `asked_on` of a run only as it hands on one
it took from a worker it dialled, naming that worker as its own link
proved it, never what the worker said; it keeps none that a run asked
at its socket says, and a node from before the word reads past it,
so its record keeps `"from"` alone, as before,
and `"commit"`, `{"repository", "id"}`, only of a run at a commit,
and `"stranger": true` only of a stranger's run, on each machine
that took it as one,
then `{"run", "at", "ended"}`, the last `Ran`
or `{"Stopped": why}`, its `why` `its asker let go` where the asker
did and `its node stopped` where the node's own stop ended the run,
as the machine whose node stopped keeps it: a machine further along,
which hears only that its reader went, keeps `its asker let go` for
the same end, and a reader that lets go once its node's stop has
begun is kept as `its node stopped`.
A node of a build from before it kept the second, one killed
outright, and one whose stop outwaited a client that read nothing,
write no last line for a run its end cut, so a run that
runs no more and has none is read as cut the same way.
A word of `"command"`
past 512 bytes, such as a lent job's script, is kept as its first 512
or fewer, cut on a character's edge, then `... (N bytes, blake3
HASH)`, its whole length and hash, so the record stays small.
The command run is the whole one, never the kept one.
The record keeps the newest and no more than 128 MiB: a line kept
that finds `runs.jsonl` past 64 MiB sets it aside whole as
`runs.jsonl.1`, in place of any set aside before, and begins a new
file, so whoever reads the record reads `runs.jsonl.1` and then
`runs.jsonl`, and what was set aside twice is gone. A file that
can't be set aside is kept on in, and the node logs why. One set
aside is let go by its age too: a line kept more than 14 days after
`runs.jsonl.1` was last written removes it, and the log says so with
its age, so a record a slow writer set aside doesn't wait on the next
64 MiB to go.
`mycelium run` prints what it writes as it comes and exits with its
code, or 255 when it couldn't run.

A run so asked is tied to its asker: the asker hangs up and it is
stopped. `mycelium run --lay` lays one that isn't, held on its
machine as a session is and asked of later by its name with
`mycelium ran`; its `Run` says `"laid"`, or `"laid_stranger"`
where it is a stranger's, and an ask of one says `"ran"`, each
beside a `"command"` that is empty ([A Laid
Run](the-socket/a-laid-run.md#a-laid-run)). A node or a link's end
from before `"laid_stranger"` reads past it, is left a run that
names no command and refuses it: it lays nothing.

`mycelium run --input` feeds the command its asker's standard input,
on the machine whose node it asks or on one a link joins that node
to, whichever of the two dialled, the input crossing the link a
piece at a time (Links, the `Run` frame; where the other machine
dialled, The Socket, `Carry`, too).
`mycelium run` reads that input whole before it asks anything, to
16777216 bytes at most (16 MiB), and refuses a longer one with
nothing asked. Its `Run` then says `"fed": {"command", "bytes"}`,
the command and how many bytes follow, beside a `"command"` that is
empty: a node from before the word reads past it, is left a run that
names no command and refuses it as every node does, `nothing to run:
name a command`, before anything starts, which `mycelium run` says as
a node older than the option, none of the input sent. Once the node
answers `Running` the asker writes the input a line a piece,
`{"Piece": base64}` of 1 to 65536 bytes (64 KiB), then `"End"`. The
node reads each such line to 87448 bytes, a whole piece in base64
and 64 more, the one most any line of its socket is read to: a plain
run's ask is read to none there, and a link's frame after its hello
to none, so the most a command may be at either is what the system
starts, said as `it didn't start` where it refuses one. The node
reads the pieces as they come, while it hands on what the command
writes, and keeps what the command has yet to take, which the count
its ask said bounds; the command is given each only once the one
before went into its pipe. Only `"End"`, come once every byte the
ask said has, closes the command's standard input. A piece that runs
past the count, an end said short of it, a piece that is empty, past
64 KiB or no base64, a line past that most or that is neither a
piece nor the end, and an asker that hangs up before the end each
stop the run as a hang-up does, and all but the hang-up answer
`{"Failed": why}`: a command never reads an early end. The shell
that reads the account's profile reads
none of the input: where a run goes through a login shell, a plain
shell ahead of it keeps the input on descriptor 3 with nothing on
the standard input, and the login shell's script takes it back
before the command. The node refuses, with nothing started, a fed
run that says a `"command"` of its own too, and one that says more
bytes than a run is fed; one that is an act names no command beside
its bytes and goes by an act's road (below, an act's input). One it
places on another machine
it asks of the link that reaches it, the `"command"` empty again
beside `"fed"` as it came, and hands the link each piece as the far
end takes one; where that link's far end is older than `feeds`, or
the machine dialled the link and the link's process on this machine
is from before a run's input, the node answers that nothing was
started and none of the input sent. The record's
first line then says `"input"`, the bytes its ask said, and its last
`"input"`, the bytes that reached the command's step where it ran
here and the bytes handed to the link where it ran there, whose own
record says what reached the command: never the bytes themselves.
A fed run is asked once: its asker's input is read once, so one a
machine turned away ends 75 and is asked of no other.

`mycelium run --commit REPOSITORY@ID` runs the command at a commit:
the one machine the run names lays commit `ID` of the repository it
declares as `REPOSITORY` in a folder made for the run, and the
command runs there. Its `Run` says `"commit": {"repository", "id",
"command"}`, the command beside the commit, and a `"command"` that is
empty, as a fed run's is: a node from before the word reads past it,
is left a run that names no command and refuses it, `nothing to run:
name a command`, before anything starts, where one that read the
command would run it with no commit laid. `mycelium run`, and a node
that handed the run on to such a node, each say that refusal as a
node from before a run at a commit. A commit that says any other word
is no request at all. The node refuses, with nothing laid, one that
says a `"command"` of its own, a `"folder"`, an `"act"` or `"fed"`
beside its commit, or no command inside it; one whose repository is
no name of 1 to 64 letters, digits, dashes and underscores, or whose
id is not 40 or 64 small hex digits, the commit's whole id; and one
asked at its socket that names no machine or several, since it is
never placed. Whoever asks, it is taken as a strictly fenced agent's,
the person's own too: what a commit holds is whatever was pushed
there. So it goes only to a machine whose strict fence runs a
command, and a refusal for that fence says first that every run at a
commit is taken so. Who asked it stays who the node judged: its
command leaves a machine as any run's does, so the judge of what
leaves one (above, the road `run`) is asked of a session's run at
a commit and never of the person's own, which it would be were
the person's read as the agent's it is fenced as. `mycelium run`
refuses `--folder` and `--input`
beside `--commit` as they are typed. A worker machine's session asks
one of its worker socket, as it asks any run of a machine it names:
the machine, the commit and the command beside it ([The Worker
Socket](the-socket/the-worker-socket.md#the-worker-socket)),
which its node asks itself as the run above. A node that places it
on another
machine asks it of the link that reaches it with the `"command"`
empty again beside `"commit"` as it came.

`mycelium run --stranger` asks a stranger's run: a command whose
code is not the person's own, as a change another person wrote is.
Its `Run` says `"stranger": true`, and any other run writes no such
key. Whoever asks, the node takes it as a strictly fenced agent's,
as it takes a run at a commit, and who asked it stays who the node
judged. The machine that runs it puts it through its strict fence's
`runs_stranger` (`fence`, above), never through `runs` or
`runs_beside`, and spares it no tree shared to its asker. One that
declares none refuses it: ``<machine> runs no stranger's code: its
strict fence declares no `runs_stranger`, so nothing ran; ask it on
a machine that declares one, and say the lack here as a finding``.
A run at a commit is a stranger's too where its repository's row
says `"others_push"` (below), whatever its ask says, and where no
words are declared for one it is refused so before anything is
laid. A node from before the word reads past `"stranger"` and
would run the command as the person's own, so none is asked: a
node hands a stranger's run on only to a machine it keeps as
saying `runs_stranger` of its strict fence, and refuses any other
with nothing asked, ``<machine> says no `runs_stranger`, as a node
from before the word or one that declares none does, so this
stranger's run went nowhere; ask it on a machine that says one,
and say the lack there as a finding``. `mycelium run --stranger`
reads the same of what its node lists (`"Machines"`) before it
asks: of the machine it names, or of any where it names none, and
where none says the word it ends 255 with that line and asks no
run, so a node from before the word is asked none. A worker
machine's session asks one of its worker socket ([The Worker
Socket](the-socket/the-worker-socket.md#the-worker-socket)). Where
the words of `runs_stranger` end without running the command, as a
launcher that can't hold its fence does, the run ends with their
code and what they wrote, and the node adds no line. An act said a
stranger's is refused whole, since an act runs its machine's own
words: ``<machine> takes no act as a stranger's run, since an act
runs only words <machine> declares: ask the act alone, as
`mycelium act NAME --on <machine>` ``. `--stranger` goes beside
`--commit` and `--input` as it goes beside a command alone.

A stranger's run that names no commit begins in a scratch its
machine makes for it alone, `stranger.<the nanosecond it began>`
in the hyphae's scratch, whose `tmp` it is told as its temporary
folder and begins in whatever folder it named: never the scratch
of the hypha it names, nor the one kept for the machine that asked,
where a later run of the person's own code begins. That scratch is removed whole as the run ends, before
its asker reads how, and one a node that stopped mid-run left goes
as a node starts there and as the next stranger's run begins
there. One a laid run that runs began in stands for as long as
that run's holder lives ([A Laid Run](the-socket/a-laid-run.md#a-laid-run)).
The run's account can hold none so.
Where `runs_stranger` runs the command as another account than
the node's, what the run wrote is that account's, and the node's
own removal is refused for want of permission. The node clears
such a scratch through the same words, as a stranger's run goes
through them: it runs `sh -c 'chmod -R u+rwX . 2>/dev/null; find .
-mindepth 1 -delete'`, begun in the scratch, which it opens as the
folder it is and through no link, strictly fenced, for 900 seconds
at the most, and removes the scratch itself after. Ahead of those
two commands the script is told the scratch's whole path, every
link in it read, and where `pwd -P` says any other folder, as
where a launcher that can't enter the folder it was given starts
in another, it ends 64 saying where it began and deletes nothing.
How it ended is said in the node's log: with the scratch that
stands, as below, or of one that is gone, `a stranger's scratch
at PATH is gone, but what clears it as the account that wrote
there` and how. It names no
word the stranger's run wrote, it goes through the shell a
stranger's run goes through, in that run's fence, and it runs
behind the run's end, which no asker waits on. A scratch that
stands after that is said once
in the node's log, `a stranger's run has ended, but its scratch at
PATH couldn't be taken away:` and why, and that node doesn't try
it again; a node that starts there tries it once. Known wrong: two
nodes that keep one scratch folder each read the other's
strangers' scratches as left by a node that stopped. A machine
that keeps no
scratch refuses it: ``<machine> keeps no scratch to begin a
stranger's run in, so nothing ran; ask it on a machine that keeps
one, and say the lack here as a finding``. One at a commit begins
in the folder its commit was laid in, as any run at a commit does.

The machine that runs it reads its repositories from the declaration
only root writes, as it reads its acts: `"repositories": {"<name>":
{"lays": [words], "says": "a line", "others_push": true}}`, `says`
left out where it says none and `others_push` where only the
person's own account and sessions push there. `others_push` is read
as `kept` is, any shape but `false` and nothing saying so: every
run at a commit of that repository is then a stranger's run. A node
from before the word refuses a row that says it, as one it doesn't
read, so it lays no commit of such a repository as the person's
own. `lays` are the words that lay a commit, the first a program by
its whole path. The node runs them exactly, as its own account,
through no shell, in the root folder with an empty environment, the
commit's id and then the folder to lay it in after them; that folder
isn't there until they make it. A node runs no git of its own and
reads nothing of what was laid: what is fetched, from where and by
what is the machine's word, never the asker's, and the words are
handed a new folder alone, so they touch no tree a session works in.
A row in any other shape, or whose first word is no whole path, is
refused as one the node doesn't read. A name the machine doesn't
declare is refused naming those it does, as they sort, whole names to
240 characters and then `, and N more`, ending on the ask that
works; a machine that declares none says what would mend that and
whose it is. The words have 300 seconds to end. Where they end with
anything but 0, or are stopped then, or leave no folder, the run is
refused with how they ended and the last line they wrote, to 240
characters, and the scratch made for the run is removed.

That scratch is `commit.<nanosecond>` in the quests' scratch, its
`tmp` made as a quest's is, and the folder laid is
`commit.<nanosecond>/tmp/<repository>`: the run begins in it, through
the launcher the machine declares for its strict fence, and is told
the `tmp` around it as its `TMPDIR`. Its record's first line says
`"commit": {"repository", "id"}` on each machine it crosses, and on
the machine that runs it `"folder"`, the folder laid. Before `Exited`
or `Failed` the node writes one more `Err` line: `<machine> keeps
what this run left at <folder>: it goes as the next run at a commit
begins there after <time>, or sooner once 8 later ones are kept`.
Nothing removes it by a clock. As a run at a commit begins on a
machine, each scratch of one that ended more than 24 hours before is
removed, and then the oldest until 7 are left; the scratch of a run
still going is never counted or removed. When a run ended is read of
its scratch's own time, set as it ends, and which runs go is kept in
the node's memory alone: a node that starts again takes every such
scratch for an ended run's.

A run that exits with 75 (sysexits' `EX_TEMPFAIL`) is read by its
asker as turned away by the machine it was sent to, as a machine's
queue turns away a run past its cores. Where its work needs `cores`
or `memory` and no machine by name, `mycelium run` asks the node
again, the work
now needing `{"other": machine}` for each machine that turned it away
beside what its asker said, and says so on its standard error, a line
each; a run that needs neither was sent nowhere for them, one that
only prefers them would go on to machines that never said them free,
and a machine the asker named has no second, so each ends 75 as it
ended. A program that itself exits 75 is asked again the same way, so
it starts once on each machine that says them free, and whatever
it wrote before then is already printed: a command run so must be safe
to start more than once, and its asker names a machine to have it
asked once. Nothing of the asker's is lost by asking again: a run
asked so reads no input, and one fed its asker's is asked once, as
above. Nothing waits between one asking and the next. It ends
as the first run that ends any other way ended, which is 255 where the
next machine couldn't run it. It ends 75, so its asker may ask again
later, once the node asked again answers anything but a machine that
hasn't turned it away, each said after the machines that turned it
away: a refusal, in the node's own words, whether or not it is of
placement, as a node too old to read `other` refuses the whole request
as none it knows; no node to ask at all, as while it restarts, with
why; or a machine that already did, should a node send it there, which
is then run there a second time and no third. An asking again that
fails once the node was asked fails as it would have the first time,
and never 75, since a machine may have the run by then: one whose
output nobody reads any more, as `| head` leaves it, ends as any such
command. A run asked on a worker that names no worker is held to that
worker, as any work asked there is, so its asking again is refused for
needing another machine than the one it is held to. Such a run goes to
another only where it needs another worker by name, a network no
machine of the person's own reaches, or `"cloud"`, which holds it to
the paid machines. A run the node never sent anywhere still ends 255,
but for one sent nowhere only for cores taken now: where some machine
in reach missed it for nothing but cores it has in all and hasn't
free, the node's refusal opens with
`the cores it needs are taken now, so ask again later;` and a space,
before its reasons, and `mycelium run` ends 75, whatever the run
needs and whether or not it may wait, since a later asking may find
them free. Memory is read the same way: a machine in reach that
missed the run for nothing but memory it has in all, four fifths of
its memory being as much as was asked, and hasn't free makes the
refusal open with
`the memory it needs is held now, so ask again later;` and a space,
and end 75 the same. One short of cores and of memory both, each of
which runs ending may give back, is told of its cores, as is a run
that one machine missed for cores alone and another for memory alone.
That 75 says no machine was sent the run, and promises
nothing: cores a machine's own standing work keeps busy never come
free, and nothing here waits or asks again, so an asker bounds its own
wait. Whatever started the command reads it as any other 75: a run
around it asks its own command again of the next machine, and a
holder parks it. A machine heard lately that says its runs in hand but
can't count the cores they take, as while a run there said none,
counts as one that lacks them free: what takes its cores is runs that
end. A machine that misses for anything besides, one out of reach,
one whose room is unheard or says no runs in hand, and one that work
may use fewer cores of in all than asked make no such refusal,
however many there are. Only a refusal that opens with the
words is read by them: a node from before them never says them, and a
machine that refuses a run handed to it says so as that run's failure,
which ends 255 whatever its words. A run whose first asking no node
could be reached for fails as any command its node doesn't answer.

A named act is a fixed command a machine declares by a name, run
there for whoever asks the name: what a cell on one machine needs
done on another that no account's run may do, as what only root may.
A machine declares its acts in `acts` of `declared.json`,
`{"<name>": {"runs": [words], "does": "a line", "apart_s":
seconds, "hyphae": [ids], "takes": {"https": [hosts], "input":
bytes}, "hands": true, "typed_within_s": seconds, "most_a_line":
runs}}`, a name being one to 64 small
letters, digits and dashes, `does`, `apart_s`, `hyphae`, `takes`,
`hands`, `typed_within_s` and `most_a_line` each left out where the
machine names
none. The
node takes them only
from a declaration sealed as for `runs`, read again at every ask,
and only where the first of an act's words is a whole path. It
looks at no program they name, in the Nix store or out of it: the
words are believed as the rest of that file is, so one in a system's
profile, which root alone writes, stays the same word across builds
and a switch that changes nothing of an act starts no node again. A
declared program in a folder an account other than root may write is
its machine's configuration's fault, and no node looks for it:
whoever may write there has words of theirs run as the node's own
account, which holds more than a fenced asker's does. A
row whose name is none, that isn't in that shape or that runs no
words is left out, and the others stand; so is one whose `apart_s`
is anything but a whole number from 1 to 4294967295, which is never
read as an act held apart by nothing, so is one whose
`typed_within_s` is anything but such a number, which is never read
as an act run for an asker the person didn't write to, so is one
whose `most_a_line` is anything but such a number, or that says
`most_a_line` and no `typed_within_s`, which is never read as an
act run as often as it is asked, and so is
one that holds any
key but `runs`, `does`, `apart_s`, `hyphae`, `takes`, `hands`,
`typed_within_s` and `most_a_line`: a key read
past is
one of them misspelt as soon as it is anything, and an act run unheld is worse
than an act not run. The node's log says each of those five, once for
what the row holds, again when that changes and again where the row
was read in between, and not at each read: as `the act <name> isn't
read, so it's left out: its "apart_s" holds <what it held>, and the
seconds its runs are held apart are a whole number from 1 to
4294967295, or the key is left out`, as `the act <name> isn't read,
so it's left out: its "typed_within_s" holds <what it held>, and the
seconds since the person's line that it runs within are a whole
number from 1 to 4294967295, or the key is left out`, as `the act
<name> isn't read, so it's left out: its "most_a_line" holds <what
it held>, and the runs it begins for one line of the person's are a
whole number from 1 to 4294967295, or the key is left out`, as `the
act <name> isn't read, so it's left out: its row holds
"most_a_line" and no "typed_within_s", and its runs are counted for
a line of the person's only where the row says the seconds since
that line`, and as `the
act <name> isn't
read, so it's left out: its row holds the key <key>, and a row holds
"runs", "does", "apart_s", "hyphae", "takes", "hands",
"typed_within_s" and "most_a_line" and no other`, the
first such key as
they sort, said before its `apart_s` where both are so, its
`apart_s` before its `typed_within_s`, and that before its
`most_a_line`, the shape of which is said before its lack of
`typed_within_s`, what it held
and the key each as JSON says it, cut at 64 letters. What was said
is kept in the node's memory alone, so a node started again says
each once more. So a new key of a row goes in two steps: the nodes
that read it first, and the rows that say it only once every node
that reads them runs such a build. How an act's words reach
root is theirs to hold, as the machine's configuration writes them
and bounds them: the node knows no such road and runs the words
exactly.

It is asked as `{"Act": {"name", "on", "with"?, "fed"?}}`, and
nothing else may be said: an ask holding any other word is no
request, so no word of an asker's reaches what runs but the one an
act takes, and nothing of theirs but the input one is fed, both
below. Between nodes it is a `Run` that names no command and says
`"act": {"name", "asker"?, "with"?}`, needing the machine
`on` and nothing else, so it goes by a run's road: who asks is
judged as a run's asker is, another machine's act is carried over
the link that proves that machine, and it is answered and kept as a
run. What a node sends on is made of the name, its word, the machine
and who it judged asks, and of nothing else a run said beside its
act. The
declaration is the grant: whoever a run is taken from may ask any
act a machine declares, in any fence, as often as it likes but for
the seconds a machine holds an act's runs apart and the hyphae it
declares an act for (each below), and reads all the act writes. `asker` is the address of the cell
asking, as the node asked proved its session by the kernel and pi's
records, never by what the asking command names; where it proves
none it says none. One asking at a socket has it cleared, unless
the ask says `from`, which a node takes only of an asker it judges
the person, as a link's end is: there it is kept where it is one to
64 letters, digits and dashes, and left out in any other shape. It
changes nothing that runs. An act is never placed: it runs on the
machine named or nowhere, counts for no cores, and no machine is
made for it. One handed on to another machine counts as a run handed
on to it does, from before that machine answers until the act says
how it ended, so that machine isn't let go under it. One the node
itself asks for a session of a worker machine, through its worker
socket ([The Worker
Socket](the-socket/the-worker-socket.md#the-worker-socket)), says
the address of that session, which the node proved there. One that
came over a link runs on this machine, where its link's end pinned
it, whatever machine it names, but for one a worker this node
dialled asks of one other machine: that is handed on to the machine
named over this node's link, counted among the runs this node takes
for that worker, and kept here `from` the worker, `on` the machine
named ([A Link](a-link.md#a-link), a worker's run).

The machine named runs the words it declares, as its node's own
account, through no launcher, no fence and no shell, in `/`, with
no variable of anyone's, the node's own among them, and nothing to
read; a folder, a quest, a need or a fence its asker's run would
carry is not read. With no variable there is no path to search, so
the words name each program whole. What it writes and how it ends
are said as a run's are, and it ends for its asker once all that
holds what it writes to has let go. The node bounds no act in time:
its words bound themselves. An asker that hangs up stops the words
the node ran, as a run's, and the record says the act stopped; what
those words started as another account, as root's work, is not the
node's to stop and runs on. One act of a name runs on a machine at
a time, the name held until the act ends for the node, so not while
work it left to another account runs on: a second asked meanwhile is
refused, never queued, as ``<machine> runs <name> now, asked by
<asker>: nothing is queued, so ask it again once that one ends, as
`mycelium act <name> --on <machine>` ``, the call lettered with the
act's own name and its machine's, the asker a cell's address, `the
person`, or `an agent no session was proved for`. Nothing asks an act
again, here or on the way: an act refused or failed ran at most once.

An act whose row says `takes` takes one word of whoever asks it,
said as `with`, and an act whose row says none takes none: what a
session on one machine must tell an act on another, as which page
to read where the sign-in is. `takes` is `{"https": [hosts]}`, or
`{"path": [folders]}` (further below), with nothing beside either
but the input an act is fed (below), each
host a name of one to 253 small letters, digits,
dots and dashes that opens and ends with a letter or digit and holds
no two dots together. The word of a row that names hosts is
an https address on one of
those hosts: it opens with `https://`, in small letters, and what
follows up to the first `/`, `?` or `#`, or to its end, is one of
the hosts byte for byte, so an address that says an account, a port
or a host in capitals is on none of them. A word, whatever act it is
for, is one to 2048 bytes of printable ASCII with no space, no `"`,
`'` or `` ` `` and no backslash; any node refuses one in another
shape before it asks or runs anything, as ``an act's word is one to
2048 bytes of printable ASCII with no space, quote or backslash, and
this ask's is not, so nothing is asked: ask it as `mycelium act NAME
--on MACHINE -- WORD` ``. A node refuses a word from an asker it
judges strictly fenced itself, before any machine is asked, as `this
node judges its asker strictly fenced, and such an asker hands an
act no word, since the act may read for it what is the person's, so
nothing is asked: ask it from a session fenced looser than strict`:
such an asker reads what is not the person's, and an act that takes
a word reads the person's own for whoever asks. An ask a link
carried was judged so where it was asked, and one a worker's session
asks goes by its worker socket, which lets no strictly fenced hold
ask at all. The word crosses each node untouched, and the
machine that declares the act judges it against the row, after the
act's hyphae and before anything runs: as ``<machine>'s act <name>
takes no word, and this ask hands it one, so nothing is run: ask it
by its name alone, as `mycelium act <name> --on <machine>` ``, since
a word is never dropped; as ``<machine>'s act <name> takes one word,
an https address, and this ask hands it none, so nothing is run: ask
it as `mycelium act <name> --on <machine> -- https://HOST/PAGE` ``;
and as ``<machine>'s act <name> takes one https address whose host
is one of: <hosts>. This ask's word is no such address, so nothing
is run: ask it as `mycelium act <name> --on <machine> --
https://HOST/PAGE` ``, the hosts the first eight as the row names
them then `and <n> more`. No refusal says the word back. A word that
passes is handed to the act's program as its one last word, after
the words the row declares, through no shell, and kept with them in
the record of runs. A row whose `takes` is in any other shape, or
names no host, stays an act and runs for no ask: as `<machine>'s act
<name> names the hosts its word may be on, and what it names is none
or no host's name, so it is run for no ask. What mends it is its
declaration naming each host in small letters, digits, dots and
dashes, or leaving "takes" out, in <machine>'s configuration, which
is for whoever keeps <machine> to bring about. No ask runs <name>
there until then:` then the telling. A node from before the word
leaves a row that says `takes` out, as any row with a key it doesn't
read, so it runs no act that takes a word; it reads past `with` on a
run that crosses it, so an act that takes none runs there as if
asked by its name alone, and a word that crosses such a node on its
way is lost, which the machine that declares the act refuses as an
ask that hands it none. One asked `{"Act"}` with a word at its own
socket refuses it as no request.

An act's word may be a path in place of an address: what a session
must tell an act that shows the person a file of the machine he
sits at. Its `takes` is `{"path": [folders]}`, with nothing
beside it but the input an act is fed, each folder a path from the
root: it opens with `/`, is in a word's shape, and no part of it
between slashes is empty, `.` or `..`, so it ends in no slash and
is not the root alone. The word is a path from the root under
one of those folders: it is from the root as a folder is, and one
of the folders with a `/` after it opens it, byte for byte, so a
folder itself is under none, and neither is a path that begins
with one's letters or climbs out of it. The node that runs the act
judges the text alone, as it does an address, and follows no link:
a link under a listed folder is handed on as any name there is,
and the act's program opens it wherever it leads, so what a listed
folder may hold is the care of whoever declares it. A file whose
name holds a space, a quote, a backslash or a letter outside ASCII
is in no word's shape, so no ask names it. The word is refused as
the address is, in its own words: as ``<machine>'s act <name>
takes one word, a path from the root, and this ask hands it none,
so nothing is run: ask it as `mycelium act <name> --on <machine>
-- /FOLDER/FILE` ``; and as ``<machine>'s act <name> takes one
path from the root under one of: <folders>. This ask's word is no
such path, so nothing is run: ask it as `mycelium act <name> --on
<machine> -- /FOLDER/FILE` ``, the folders the first eight as the
row names them, `and <n> more` after them.
A row whose `path` names no folder, or what is none, stays an act
and runs for no ask: as ``<machine>'s act <name> names the folders
its word may be under, and what it names is none or no folder's
path from the root, so it is run for no ask. What mends it is its
declaration naming each folder from the root, with no `.` or
`..` part, no space, quote or backslash and no slash at its end, or
leaving "takes" out, in <machine>'s configuration, which is for
whoever keeps <machine> to bring about. No ask runs <name> there
until then:`` and the telling. So does a row that says `https` and
`path` both, since its program is handed one word and which kind a
word is would be the node's to choose: as `<machine>'s act <name>
says its word is an https address and says it is a path too, and an
act takes one word of one kind, so it is run for no ask. What mends
it is its declaration leaving out the "https" or the "path" of its
"takes", in <machine>'s configuration, which is for whoever keeps
<machine> to bring about. No ask runs <name> there until then:`
and the telling. A node from before `path` reads such a row's
`takes` as in no shape, and runs it for no ask in the words of a
row that names no host.

An act whose row says `"input"` in its `takes` is fed its asker's
input, as a fed run is: what a session on one machine must hand an
act on another that is no one word, as the review it posts where
the sign-in is. Its `takes` is `{"input": bytes}`, for an act
that takes no word, or `{"https": [hosts], "input": bytes}`, for
one that takes both, `bytes` a whole number from 1 to 16777216: the
most the act is fed. The ask says how many bytes follow, `"fed":
bytes` beside the act's name, and once the node answers `Running`
the lines after it carry them as a fed run's do, `{"Piece":
base64}` and `"End"` last, read, counted and stopped by a fed run's
rules. Between nodes it is the act's `Run` saying `"fed":
{"command": [], "bytes"}` beside its `"act"`, a fed run that
names no command, so it crosses a link as a fed run does and no
node from before it is sent a name it can't read. The machine that
declares the act judges the count against the row, after its word
and before anything runs: as ``<machine>'s act <name> takes no
input, and this ask says input follows, so nothing is run: ask it
without `--input` ``, since input is never dropped; and as
`<machine>'s act <name> takes <most> bytes of input at most, and
this ask's is <bytes>, so nothing is run: feed it <most> bytes or
fewer`. An act whose row says input, asked with none, reads an
empty input and is refused nothing. Input that passes is the
standard input of the act's program, each piece as it comes and
closed once its end was said; the record of runs keeps its count as
a fed run's, `"input"`, and never the bytes. A node refuses input
from an asker it judges strictly fenced itself, before any machine
is asked, as `this node judges its asker strictly fenced, and such
an asker feeds an act no input, since the act may do with it what
is the person's to do, so nothing is asked: ask it from a session
fenced looser than strict`; an ask a link carried, or a worker's
session asks, is held as for a word. And input bound for another
machine is put to the one judge of what leaves a machine first, as
a fed run's is (above), which keeps it as ``<here> sends <machine>
no input of this session: its node finds it on no hypha its realm
shares, so its words stay and nothing is asked: ask the act without
`--input` ``, with nothing said to any link. A row whose `input` is
anything but such a number stays an act and runs for no ask: as
`<machine>'s act <name> names the most bytes of input it is fed,
and what it names is no whole number from 1 to 16777216, so it is
run for no ask. What mends it is its declaration naming one, or
leaving "input" out of "takes", in <machine>'s configuration, which
is for whoever keeps <machine> to bring about. No ask runs <name>
there until then:` and the telling. A node from before the word
reads a `takes` that says `input` as one in no shape, so it runs
that act for no ask, and refuses a run that says an act and `fed`
with nothing started, as `an act takes no input, so nothing was
started:` and the telling; the node that handed the act on says
that as `<machine>'s node is from before an act's input, so nothing
ran there. What mends it is a build of mycelium there that feeds an
act its input, which is for whoever keeps <machine> to bring about.
No ask feeds an act there until then:` and the telling. One asked
`{"Act"}` with `fed` at its own socket refuses it as no request,
which `mycelium act` says as `this machine's node is from before an
act's input, so nothing ran. What mends it is a build of mycelium
here that feeds an act its input, this command's build or a later,
which is for whoever keeps this machine to bring about. No ask from
here feeds an act until then:` and the telling, none of the input
sent. `mycelium act NAME --on MACHINE --input` reads its standard
input whole before it asks anything, to 16777216 bytes at most, as
`mycelium run --input` does, and asks once.

An act whose row says `apart_s` has its runs held that many seconds
apart on its machine, for a command that costs something each time
it runs, as one that ends a program so the system starts it anew:
asked inside its seconds by twenty cells that each meet the same
fault, it runs once. Each of the twenty is told the same second, and
an ask at that second runs, so a refusal counted from a run says that
the run may have mended what the ask was for, to look again first and
to ask only where the fault still stands: told the second alone,
cells that obeyed it would run the act once every `apart_s` for as
long as they did.
The seconds are counted from the end of the last run of that act the
node began, however it ended. A run whose program didn't start
counts as ended, since that is what paces an act that can't start. A
run ends, for the node, when the command it ran for the act ended or
when its asker let go of it, which stops that command: what the
command started as another account, as root where it reaches it, runs
on unwaited for, so the seconds can be up sooner after that has ended.
A node keeps none of this on disk, so one started again counts
each such act as ended at its own start, since it can't know how
lately the node before it ran one; a run still going when its node
stopped is unknown to the node after it. Each node keeps its own, so
two nodes of one machine that read the same acts each hold an act
apart, and to one at a time, for what it began itself. A machine
that joins two realms runs a node for each and tells its acts to
its home realm's node alone: the declaration the other node reads
holds no `acts`, so that node answers an act's name as one the
machine doesn't declare. All of it is whole seconds of the
machine's clock, a time kept being the first whole second not before
it; a time kept that the clock hasn't reached, as after the clock was
set back, is taken as the clock's own, so no act is held longer than
its seconds from any ask. An ask made sooner is refused, never
queued, and an ask at the second its refusal says runs. Where the
node ran one, as ``<machine> runs <name> no sooner than <seconds> s
after its last run there ended, which was at <HH:MM:SS>Z: nothing is
queued, and that run may have mended what this ask was for, so look
again first and, where it still stands, ask it again at <HH:MM:SS>Z,
as `mycelium act <name> --on <machine>` ``; where it has run none
since it started, as ``<machine> runs <name> no sooner than <seconds>
s after its last run there ended, and its node, which has run none
since it started at <HH:MM:SS>Z, counts from that start: nothing is
queued, so ask it again at <HH:MM:SS>Z, as `mycelium act <name> --on
<machine>` ``.
Each time is UTC, and one in another day than the ask's says it, as
`00:59:30Z on 13 Dec`, and one in another year its year too, as
`00:59:30Z on 1 Jan 2027`. A second ask while one of its name runs can
be told no second, since that one hasn't ended: it is told that the run
going may mend what it met, and that it waits past that end, as
``<machine> runs <name> now, asked by <asker>: nothing is queued, and
that run may mend what this ask is for, so look again once it ends;
where it still stands it runs no sooner than <seconds> s after that
end, and an ask before then is told the second, as `mycelium act
<name> --on <machine>` ``. The
seconds are the machine's to declare and the
node's to keep: a node from before `apart_s` reads past the word and
holds nothing apart, as every node did of any key it didn't know
until a row was held to its three keys; a node since leaves such a
row out, above.

An act whose row says `hyphae` runs only for sessions of the hyphae
it names, each by its id, `HYPH-` or `QEST-`, a date and six letters
or digits, the same hypha under either word. It is judged on the
machine that declares the act, as the act is about to run, and by
no word of the ask: the node reads the hypha of the asking session
from the presence it holds of it, found by the asker's address and,
together, the machine the ask came from or the worker it says it
was asked on, so a session of the same address on another machine
lets nothing. The person is no session and is held to no hypha: an
act they ask runs. A session of another hypha is refused, with
nothing run, as `<machine> runs <name> only for sessions of <hypha>,
and yours is of <hypha>. Ask it from a session of one of those, or
have its declaration there name yours`, the hyphae named said as the
first and, where there are more, `and <n> more`; and a session the
node holds no presence of, one whose presence names no hypha or
what is no id, and an agent no session was proved for, as
`<machine> runs <name> only for sessions of <hypha>, and its node
holds no hypha of yours. Ask it from a session of one of those`. A
row whose `hyphae` names none, or holds what is no hypha's id, runs
for no one, the person among them, and is refused as `<machine>'s
act <name> names the hyphae it runs for, and what it names is none
or no hypha's id, so it is run for no one`, then what mends it,
whose that is and the telling; one whose `hyphae` is no list of
words is no act, as any row out of shape. This is a filter and no
proof: the hypha a node holds of a session is what that session's
own node said of it, and a session writes its own presence. It keeps
an act from the sessions it wasn't declared for; it holds nothing
against a node that says otherwise of its session, so no act is
declared whose harm depends on who asked. A node from before the
key leaves a row that says it out, above, so a row says it only
once every node that reads it runs such a build.

An act whose row says `"hands": true` hands its asker a file. An
act answers in what it writes, a line of a link at a time, so what
it has for its asker at any size, as a repository's bundle, crosses
by the bulk road. Where a row says `hands`, its act's run is given a
folder of its own, and the one file its program leaves there is sent
to the machine that asked the act, into the scratch of its asker's
hypha. The folder lies under the node's own state, its account's
alone, and is named whole in `MYCELIUM_ACT_HANDS`, the one variable
such a run has. The program names its file on the last line it
writes to its standard output that holds anything: one JSON object
of 1024 bytes at the most whose `file` is a plain name as a bulk
stream's are, `bytes` how many bytes it holds and `sha256` their
sum, any other key read past. Its asker hears all it writes, that
line too. Where the run ends well the node sees that the file lies
in the folder as named, a plain file of one name with those bytes
and that sum, and takes it as a send ([A File an Act
Hands](the-bulk-road.md#a-file-an-act-hands)); only then is the act
said to have ended well. Whatever else lies in the folder goes with
it: once the send is over, or at once where nothing is sent. A
folder a node that ended left goes as the next such run's is made.

Where the file goes is the node's word and nobody else's: the machine
is the one whose own link brought the ask, and the hypha the one the
node holds of the asking session on that machine, read as for `hyphae`
above, so a filter and no proof. No word of the ask names either, and
none of the program. What the node knows before the act runs refuses it
then, with nothing run. One asked on the machine itself, as `<machine>
hands <name>'s file to the machine that asked, and this ask was made on
<machine> itself. Ask it from a session on another machine`. One
another node handed on, which came from that node, `<through>`,
whatever it says of where it was asked, as `<machine> hands <name>'s
file only to the machine whose link asked, and <through> asked for
another machine. Ask it from a session on <through>`. One whose asker,
on `<from>`, the node holds no hypha of, the person among them, as
`<machine> hands <name>'s file into the scratch of its asker's hypha on
<from>, and the session that asked extends none. Ask it from a session
that extends a hypha`. One asked from a machine, `<to>`, the node keeps
no way to that carries a bulk stream, as `<machine>'s act <name> hands
a file, and <machine>'s node keeps no way to <to> that carries a bulk
stream, so it wasn't run. What mends it is a link between the two over
SSH or a provider's program, which is for whoever keeps <machine> to
bring about. No ask hands a file to <to> until then:` then the telling.
One asked from a machine that doesn't declare `takes_bulk`, as
`<machine>'s act <name> hands a file, and <to> doesn't declare that it
lands a bulk stream ("takes_bulk"), so it wasn't run. What mends it is
a build of mycelium on <to> that lands one, which is for whoever keeps
<to> to bring about. No ask hands a file to <to> until then:` then the
telling. One asked while the node has 64 sends in hand, in the bulk
road's words for that. And one whose folder can't be made, as
`<machine>'s act <name> hands a file, and it wasn't run, since its node
couldn't make the folder its run leaves that file in: <why>. What mends
it is the folder of the node's state letting the node's account make a
folder in it, which is for whoever keeps <machine> to bring about:`
then the telling.

An act that ran and left nothing to send ends as one that didn't start
does, 255 to its asker, in words: `<machine>'s act <name> ran and named
no file it hands, so nothing was sent: an act that hands one ends its
standard output on a line that is one JSON object of "file", a plain
name of 64 bytes at the most, "bytes" and "sha256". What mends it is
the program <machine> declares for <name> writing that line, which is
for whoever keeps <machine> to bring about:` then the telling; and
`<machine>'s act <name> ran and named <file> as the file it hands, and
<why>, so nothing was sent. What mends it is the program <machine>
declares for <name> leaving the file its line names, which is for
whoever keeps <machine> to bring about:` then the telling, `<why>` one
of `the folder of its run holds no such file`, `it is no plain file`,
`it bears another name as well`, `it holds <n> bytes where the act's
line says <n>`, `it hashes to another sum than the act's line says` and
`it couldn't be read (<why>)`, the error's own words kept to 60 bytes.
So is one whose file is handed by a name the node still sends for that
hypha and machine, or that can't be counted among the machine's holds,
in the bulk road's words. One that ends otherwise than well ends as it
did, and nothing is sent. What the machine sent to refuses once the
stream runs is said to no asker: the act ended well, and the file
doesn't come. A node from before the key leaves a row that says it out,
above, so a row says it only once no node that reads it is from before
the key; and the machine sent to takes the file only where its own
mycelium knows a handed file.

An act whose row says `typed_within_s` runs only for the session
the person is writing to: one the node of the machine that declares
the act itself saw them write to, at most that many seconds ago. It
is for an act that does something before the person or in their
name, as one that opens a page on the machine they sit at, and it is
judged on the machine that declares the act, after the act's hyphae
and before anything runs, by nothing the ask or the asking node says
but the address of the session that asks. The node holds a line of
the person's to a session in three ways and no other, each seen by
itself or taken from a program it proved. One is a steer it took at
its own socket, saw the person's
own login say, laid `typed` on and proved the launcher or the
portal asked (The Person's Marks), and of no other surface, a page
among them, once
that steer was written into an inbox here or
answered as told by the link that took it to the session's machine:
it holds it for each session the steer was routed to, by the address
the session is listed under and that machine. The other is a line a
session's own pi said typed at the node's own socket (`Typed`),
where the node read that session's commands as fenced away from its
pi (`fenced`): unfenced, a command could have been the pi. The
third is the word of the program that hands the person's keys on
to a cell's terminal that keys went to that cell (`Keyed`, The
Person's Marks), taken from the program the machine declares as
`proves_keys` alone. It holds
no line on any other word: not a steer told on a link's end's word,
not a mark another node keeps, and not a line typed at a worker
socket, which is marked unfenced always. One time is kept for an
address, the newest, read on the node's own clocks as the line is
held, the one that never runs back and the time of day, the longer
age of the two being the line's so that a machine's sleep is
counted, in memory alone and 4096 addresses at most, the oldest
going first. So a node that started again holds
none, and refuses every such act until the person next writes to its
asker. The session is found by its address and, together, the
machine the ask came from or the worker it says it was asked on, so
a session of the same address on another machine lets nothing. The
person asking at the node's own socket is no session and is held to
no line: an act they ask runs. A run a line let says when that
line was seen: the machine that declares the act keeps `"typed_at"`
beside `"at"` in its record of that run, when its node saw the
line, read on that node's own clock in the look that judged the
line's age and written as `"at"` is. A run that rested on no line,
as the person's own or one of a row that names no seconds, keeps no
`"typed_at"`, and no other machine the act crosses keeps one.
An asker the node judged strictly
fenced itself, or one a machine it didn't dial says is, is refused
whatever line the node holds, as `<machine> runs <name> only for a
session the person sent a line to, and no strictly fenced session is
taken as one, so nothing is run: ask it from a session fenced looser
than strict`: such an asker reads what is not the person's. A
worker the node dialled has all it asks read as strict here, and
stops its own strict holds at its worker socket. An ask that names
no session, as one a link carried with no address or with one in no
address's shape, and an agent's no session was proved for, is
refused as `<machine> runs <name> only for a session the person sent
a line to, and its node was told no session's address for this ask,
so nothing is run: ask it from a session's own tools`. A session
the node holds no line to is refused as `<machine> runs <name> only
within <seconds> s of the person's line to <address>; its node,
started <HH:MM:SS>Z, saw none. Tell their steward what it would do,
or ask once they write to <address> from there`, the node's start
said as its day alone where that is not today, as `28 Feb`, and
with its year where that is another; and one whose newest line is
older, as `<machine> runs <name> only within <seconds> s of the
person's line to <address>; the newest its node saw was <seconds>
s ago. Tell their steward what it would do, or ask once they write
to <address> from there`. The seconds end early as the person
goes away, where the node is told the file that says whether they
are at its machine (`mycelium node --here-mark FILE`). It reads that
file as each such act is asked, by one look that waits on nothing,
and while the file says `away` a session whose newest line the node
saw no later than the file was last written, to the millisecond, is
refused as `<machine> runs <name> only while the person is at it:
they went away <seconds> s ago. Nothing is run, now or at their
return: say so in your reply, and ask again once they write
to <address> from there`, the seconds counted from that write. So the
line that sends the person away lets no such act run once its away
word is laid, and since a refused act is kept nowhere, nothing runs
at their return. A line the node saw after that write lets its
session ask: the word is the whole machine's, and a person writing
to one session is at it. The file only narrows. A node told none, as
one on a machine the person never sits at, and a file that isn't
there, can't be read, reads empty or holds any other word leave the
act held by its seconds alone, and what a made machine keeps of its
maker's word is not read. None of the three names a command
for the person: a session can't make them write. Each of the five
is under 240 characters at a machine's name of 34 letters and an
act's of 24, with seconds of five digits and an address of six
letters. What it doesn't
hold. Once the file says `here` again, a line from before the person
went away lets its session ask for what is left of its seconds. A
key the person types in a window joined to a session on
another machine passes one program of this machine's alone, the
one that hands it on, so it lets an act run only where that program
says `Keyed` and the machine declares it as `proves_keys`: where
either lacks, such a session is vouched only by a line sent it from
the launcher or the portal, as this machine proves. The proof of a
surface, of a pi and of that program
holds against habit and mistake, not against a process of the
person's account that no fence holds (The Person's Marks). The
address of a session on another machine is that machine's node's
word. And a line vouches for every act so held that its session
asks within the seconds, not for the one thing the line asked for,
so a row names few. A node from before the key leaves a row that
says it out, above, so a row says it only once every node that
reads it runs such a build.

An act whose row says `most_a_line` beside its `typed_within_s`
begins at most that many runs for one line of the person's to the
session that asks: the node of the machine that declares the act
counts the runs it began for the newest line it saw them write to
that session, and refuses the ask past the number until they write
to that session once more. It is for an act a session has no cause
to run twice for one line, as one that raises a window, where
seconds between runs (`apart_s`) would hold every other session's
ask out as well. The count is one session's against its own line: a
number for each act so declared, kept beside the time of that line,
in memory alone, and gone with the line, so a newer line to a
session begins each of its counts at none, a session that spent its
line keeps no other session from the act, and a node that started
again holds neither line nor count. The word that keys went to a
cell (`Keyed`) bears no key and comes every few seconds for as long
as the person types, so one that follows the line kept for its cell
on that machine by less than fifteen seconds is more of that line
and keeps its counts, and one that follows by fifteen or more
begins a line. It is judged where the act is
declared, last of what the row holds an ask to, twice: where the
line is spent the ask is refused and the act is held as running for
no one; and as the act begins the run is counted, in one step with
the reading of the count, so two asks made at once never both take
a line's last run. An ask refused for anything else, as for its
word, its file or the seconds the act's runs are held apart, began
nothing and is not counted. The person asking at the node's own
socket is no session and is counted against no line. The ask past
the number is refused as `<machine> ran <name> <N> times for the
person's newest line to <address>, its most a line. Tell their
steward what it would do, or ask once they write to <address> from
there`, `<N> times` said as `once` where the row says 1; and where
that line is gone from the node as the run is counted, as a session
it holds no line to is, above. A node from before the key leaves a
row that says it out, above, so a row says it only once every node
that reads it runs such a build.

It is refused, with nothing run, and each refusal ends with the ask
that works from where its asker stands or, where no ask does, says
what would mend it and whose that is to bring about, that no ask
runs the act until then, and ends `a session that meets this tells
its orchestrator, as a finding`, the telling: it is no asker's to
mend and nothing the person is asked for. As ``an act's name is one
to 64 small letters, digits and dashes: ask one its machine declares,
as `mycelium act NAME --on MACHINE` ``; as ``an act runs the words its
machine declares and no others: this ask names a command too, so
nothing is run; ask the act by its name alone, as `mycelium act NAME
--on MACHINE` ``, for a `Run` that says `act` beside any command; as
``an act names the one machine it runs on, and this ask for <name>
names none or several: ask it as `mycelium act NAME --on MACHINE` ``,
for one needing no machine or more than one; as ``<machine> declares
no act named <name>; it declares: <names>; ask one of those by its
name, as `mycelium act NAME --on MACHINE` ``, the names the first 16
as they sort then `, and <n> more`; where it declares others in rows
its node leaves out for a cause it says, below, as ``<machine>
declares no act named <name>; it declares: <names>. It declares these
too, in rows its node doesn't read, so none of them is run, and an
ask for one says what its row holds: <names>. Ask one its node reads
by its name, as `mycelium act NAME --on MACHINE` ``, the rows left
out said before the call, which the refusal still ends by, and
counted the same; as `<machine> declares an act
named <name> that its node doesn't read, so it isn't run: <why>. What
mends it is <what>, which is for whoever keeps <machine> to bring
about. No ask runs <name> there until then:` then the telling, where
its row is left out for its `apart_s`, for its `typed_within_s`,
for its `most_a_line` or
for a key no row holds,
`<why>` what the log's line says after its colon, and `<what>`
`<machine>'s configuration declaring it so` for either's seconds
and for its `most_a_line`, and
`<machine>'s configuration declaring it by those keys alone, or a
build of mycelium there that reads that one` for a key; as
`<machine> declares no acts,
so none named <name>. What mends it is <machine>'s configuration
declaring one, which is for whoever keeps <machine> to bring about.
No ask runs an act there until then:` then the telling, where it
declares none; as `<machine> declares no act named <name>, and its
node reads none of the acts it does declare: <names>. What mends it
is <machine>'s configuration declaring each as its node reads it,
which is for whoever keeps <machine> to bring about; an ask for one
of those by its name says what its row holds. No ask runs an act
there until then:` then the telling, where its node reads no row and
leaves at least one out so, the names counted the same; as `what
<file> declares can't name an act: <why>.
What mends it is <machine>'s configuration, which lays that file,
and that is for whoever keeps <machine> to bring about. No ask runs
an act there until then:` then the telling, where the declaration
isn't sealed or can't be read, `<why>` then `it can't be read: it
isn't a plain file` of a folder, a pipe or a device standing there,
which is never waited on, `it can't be read: it holds more than
16777216 bytes` of a file longer than that; as `what <file> declares
can't name an act: its file has given no answer, and no reading of it
is kept. What mends it is the disk that file lies on answering
<machine>'s node, which has read nothing of it since it started, and
that is for whoever keeps <machine> to bring about. No ask runs an act
there until then:` then the telling, where the file has never answered
the node; as
`<machine>'s act <name> runs <program>, which is no
whole path, so it isn't run. What mends it is its declaration naming
that program by its whole path, in <machine>'s configuration, which
is for whoever keeps <machine> to bring about. No ask runs <name>
there until then:` then the telling; and as a run is where its asker
or its machine is. A program that isn't there fails as a run's does,
`{"Failed": "it didn't start: <why>"}`.
A node from before the word reads past `act` and is left a run that
names no command, which every node refuses before anything runs, and
a link's end from before it drops the word likewise: the asker reads
`<machine>'s node is from before named acts, so nothing ran there.
What mends it is a build of mycelium there that has them, which is
for whoever keeps <machine> to bring about. No ask runs an act there
until then:` then the telling. One whose own node is older has the
ask refused as no request. A node keeps each refusal it makes of an
act in its log, as `a run is refused: <why>`.

Each machine an act crosses keeps it in `runs.jsonl` as a run, as
`{"run", "at", "by", "sessions", "from", "on", "act", "asker"}` and
`"command"`, the words run, its word the last where it took one, on
the machine that runs it, then its
end as a run's, in the same record under the same bound: 64 MiB a
file, the newest and the one set aside before it, `runs.jsonl.1`.
`mycelium act NAME --on MACHINE` asks it once, `mycelium act NAME
--on MACHINE -- WORD` with its one word,
prints what it writes as it comes and exits with its code, or 255
where it didn't run or its end was never heard, saying which: once
a node answered `Running` the act may have run. Of a node here from
before the word it says so in place of that node's words, as `this
machine's node is from before named acts, so nothing ran. What mends
it is a build of mycelium here that has them, this command's build
or a later, which is for whoever keeps this machine to bring about.
No ask from here runs an act until then:` then the telling. Of one
that reads acts and no word with one, asked with a word, as `this
machine's node is from before an act's word, so nothing ran. What
mends it is a build of mycelium here that reads one, this command's
build or a later, which is for whoever keeps this machine to bring
about. No ask from here hands an act a word until then:` then the
telling.

A watch sends the whole state first, `SessionsChanged` and
`MessagesChanged`, then each change: `SessionChanged`,
`SessionForgotten` and `Message`. A client that falls too far behind is
let go, and connects again for the whole state.

A watch that says `"messages_only": true` is sent no session: its first
state is `MessagesChanged` alone, and the one change it is sent is
`Message`. A session's watch of its own messages reads no session, and
was sent every one whole as it opened and each again as it changed,
which among thousands of sessions on one node was most of what the node
wrote. The word is left out where it is false, and a watch that leaves
it out is sent sessions as every watch was before the word. A node from
before the word reads past it and sends sessions all the same, so a
watcher that asks it still reads past a session it is sent.

A watcher reads a change of a kind it doesn't know as `Otherwise`, a
change of nothing it keeps, and reads on: a watch stands longer than the
build its watcher started on, and a node of a later build sends kinds
that build never read. Such a kind is one name over whatever it holds,
or its name alone. A change of a kind the watcher knows whose body it
can't read is not `Otherwise` to it but a line it can't read, and so is
a line that names no kind or two. `mycelium watch` prints a change it
read as `Otherwise` as the line `"Otherwise"`, a text and no object,
where each other line it prints is an object.

A group is named by dot-separated tokens: the mesh's `#quest/4uhc5q` is
`quest.4uhc5q`, and a peer's `@4UHC5Q` is `peer.4uhc5q`. A pattern takes
`*` for any one token and a final `>` for one or more.
