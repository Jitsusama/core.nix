### An Act Asked Kept

A named act is asked once and never queued ([The
Socket](../the-socket.md#the-socket), a named act): one whose
machine is out of reach, runs the act for another, holds its runs
apart or is of a build from before the act is lost with whoever
asked it, and a session a worker machine holds keeps nothing past
itself. An act asked kept is the node's to see through instead. The
node asked writes the ask down, answers a name at once, and asks the
act's machine until the act's program has run to an end there,
whatever becomes of the session that asked.

`{"Act": {"name", "on", "with"?, "fed"?, "kept": true}}` asks it at
the node's own socket, and `mycelium act NAME --on MACHINE --kept`
writes it, with `-- WORD` and `--input` as for any act. `kept` left
out or `false` is an act asked once. A node keeps only what is asked
at its own sockets: one that says `from`, as a link's end does, is
refused as `MACHINE keeps an act only as the node it is asked of,
and this ask says it came from another machine, so nothing is
kept:` and the telling. Before anything is kept the node refuses, in
the lines an act asked once is refused by, a name no act goes by, a
word in no shape one has, a word or input from an asker it judges
strictly fenced, input that leaves the machine where the judge of
what leaves keeps it, and input said and not sent. It asks no
machine first, so what the act's machine would refuse, an act it
doesn't declare among them, is not known as the ask is kept.

The asker is answered as a run that says one line and ends 0, the
`Running` naming the machine that keeps it: `{"kept": NAME, "act",
"on", "kept_at"}`. `NAME` is a laid run's in shape, the keeping
machine's name, a colon and sixteen small letters, so it is read by
the roads a laid run is ([A Laid Run](a-laid-run.md#a-laid-run)).
`kept_at` is the second the keeping machine's clock read as it wrote
the ask down. Where the act is fed, the line comes once its input
has come whole: an asker that hangs up before then keeps nothing.
Once the line is said the ask is the node's, and its asker hanging
up stops nothing. Asked twice, two are kept, each under its own
name: no word lays one once.

What is kept lies under the node's state, in the folder `acts-kept`
beside `runs.jsonl`, the account's alone, by the name's letters: a
record of the act's name, its machine, its word, how many bytes it
is fed, who asked as the node judged them and, where it proved one,
their session, its address and its hypha, the hold a worker's
session asked in, how often its machine was asked and the refusal it
waits on, its first 1024 bytes; its input; and what its program
wrote the last time it was asked, standard output and error as one,
the newest 4194304 bytes (4 MiB) at the most in two files of half
that each, as a laid run's is kept. The record and the input reach
the disk, and the folder's entry for them, before the line is
answered, so an act answered as kept is lost by no stop of the node
or its machine; what its program wrote is written as it comes and
may be short of its last bytes after a stop. The folder crosses no
link and no other machine reads it back: an input may hold the
person's words, and goes only to the act's machine, as the act is
fed.

The folder is held whole to 1073741824 bytes (1 GiB), ended acts
counted. An act that has not ended counts as its input and the 4 MiB
its program may write, and an ended one as what is kept of it, its
input let go as its program ends. As one is kept and the folder
would pass that, those that ended longest ago are let go first, and
one not ended never; each is let go 7 days after it ended besides,
as another is kept. Where those not ended leave too little, the ask
is refused as ``MACHINE keeps acts asked kept in 1073741824 bytes at
the most, which those not ended fill, so this one isn't kept and
nothing is asked: take one back with `mycelium ran NAME --end`, or
ask this one without `--kept` ``. A node keeps 64 that have not
ended, and refuses one more as ``MACHINE keeps 64 acts asked kept
that have not ended, the most it keeps,`` and the same two ways. A
folder that can't be written refuses the ask as ``MACHINE couldn't
write this act down, so it isn't kept and nothing is asked: WHY. Ask
it without `--kept`, which asks it once and keeps nothing``, `WHY`
the first 60 bytes of what the machine said of the write.

One keeper in the node asks each kept act, and a node that starts
reads the folder and takes up, within its first minute, each the
node before it kept that has not ended, oldest first, saying in its
log `MACHINE takes up the act it keeps as NAME, which has not ended
and no keeper here asked: it is asked on`. Each asking is the act asked once, by the road it
would go if its session asked it at that second, so nothing new
crosses a link and the act's machine may be of any build that runs
acts. Who asks is not proved again: the node vouches for the session
it proved as it kept the ask, as who it judged then, and the act is
told that session's address as its `asker`. A machine that judges an
act's asker by more than that, the hyphae it declares the act for or
the seconds since the person typed, judges what the keeping node
says at each asking, and refuses one whose session's presence has
gone.

Only a code the act's program ended with is an end, whatever the
code: the record keeps it, with what the program wrote. An asking
that any node refused, that failed before its program began, or
whose end was never heard is asked again, and never given up. So an
act asked kept may run more than once where its end was lost on the
way back: asking one kept is its asker's word that the act writes
nothing twice. It is asked again at once as a link comes that the
node held none of when it last asked; at the second a refusal names,
where a machine that holds an act's runs apart says `ask it again at
HH:MM:SSZ`; and otherwise after a wait that begins at 1 s and
doubles to 30 s, each drawn from its half up by the act's name and
its count, so acts refused together aren't asked again together. A
link that comes begins the waits anew. What its program wrote at one
asking takes the place of what it wrote at the one before.

`mycelium ran NAME [--wait [--within SECONDS]] [--output] [--end]`
reads one, by the ask and the codes of a laid run. Its line is
`{"name", "machine", "state", "began_at", "ended_at"?, "code"?,
"how"?, "said", "cut_bytes"?, "act", "on", "with"?, "asks", "why"?}`:
`machine` is the one that keeps it and `on` the act's; `began_at` is
`kept_at`; `state` is `"runs"` until the act ended, and the ask ends
3; `asks` counts each asking the keeper made, those refused on this
machine among them; `why` is the refusal it waits on, the newest, in
the words of the node that refused, and is left out before the first
and once it ended. Ended, the ask ends with the act's own code.
`--output` answers what the program wrote the time it ran to an end.
`--end` takes back one that has not ended: nothing more is asked,
all that is kept of it is let go, and the line says `"state":
"ended"`, `"how": "asked"` and no code, the ask ending 0; an act
that runs on its machine at that second runs on, and its end is kept
nowhere. Only the person and a session of the hypha it was kept for
take one back, any other being refused as `NAME was kept for a
session of HYPHA, asked on MACHINE: only a session of the hypha an
act was kept for, and the person, take it back, so it is asked on`.
The same two alone read what it wrote, since an act may run for
some hyphae alone and what it writes is theirs: any other's
`--output` is refused in the same line, ending ``read what it wrote,
so nothing of that is told: ask how it stands without `--output` ``.
How one stands is told to any session of its realm, as a laid run's
is.

A session a worker machine holds asks it at its worker socket ([The
Worker Socket](the-worker-socket.md#the-worker-socket)), and reads
it there.

A node from before this refuses the ask as no request, with nothing
kept and nothing asked, which `mycelium act` says as `this machine's
node is from before a kept act, so nothing was kept and nothing ran.
What mends it is a build of mycelium here that keeps one, this
command's build or a later, which is for whoever keeps this machine
to bring about. No ask from here is kept until then:` and the
telling. A `mycelium` from before it refuses `--kept` as a word it
doesn't know, and exits 2.

Known wrong: nothing tells the asker as its act ends or as it first
waits; it reads its name. The judge of what leaves this machine is
asked at each asking through the node's own socket, so input kept
for a session that ended is held to what that judge says of a
session it can't read. An act taken back while its program runs is
not stopped on its machine. A disk that fills leaves a record's
count or its end unwritten, and the act is asked again by the node
that starts next. A worker machine's node keeps its state on its
boot disk, which an image swap replaces: an act kept there is lost
with it, and an ask of its name ends 4, nothing kept under it, which
is its asker's to read and ask anew.
