# A Mac's Mycelium Keeps Up

What keeps a Mac's mycelium node at the newest green with nobody asked:
the Mac builds mycelium's check itself at each green and, where it
passes, asks its own update for the node at that commit.

| File               | What it holds                                         |
| ------------------ | ----------------------------------------------------- |
| `darwin.nix`       | the module: the options and the launchd agent         |
| `keeps-up.sh`      | one look: read the green, build, record, ask, or wait |
| `keeps-up-test.sh` | the cases a look is held to, over stand-ins and git   |
| `checks.nix`       | what a Mac's agent is given, and the script's cases   |

No signed build of mycelium is made for a Mac, so a Mac takes none as
Linux's machines do: what compiles and passes on Linux can fail on macOS,
and `checks.<system>.mycelium`, built on the Mac, is the only word that a
commit's node runs there. That check ran only when a session started it,
and the Mac's node moved only by a change to its machine repository's
lock. On 16 December 2026 it stood three days behind every other machine
before anyone asked why.

## What a Machine Says

A Mac takes it by importing `darwinModules.mycelium-keeps-up` beside
`darwinModules.update-to-main`, and says three things:

- `jitsusama.mycelium-keeps-up.remote` and `flake`, core's repository as
  git fetches it and as a flake that takes a commit as its next part;
- `jitsusama.mycelium-keeps-up.input`, the input of its own flake its
  node is built from, which it pins for the node alone;
- `jitsusama.update-to-main.follows.<input>` with `asked = true`, the
  repository and its signers, and its primary user among `askers`. A
  machine that leaves either out, or imports this with no
  update-to-main beside it, doesn't evaluate.

The lock's pin of that input is then only the floor. update-to-main
builds the input at a commit an ask names only where the commit is on its
main, signed by one of its signers, and no older than the pin or than
what the Mac last ran, and it keeps the commit while it is ahead of the
pin ([machines]).

## What a Look Does

`keeps-up.sh` opens with each step. In short: it reads the commit
`refs/mycelium/green` names; a green it hasn't asked for is built here,
four jobs of four cores; a pass is asked of update-to-main once nobody
has touched the Mac for two minutes; a red is built once more at the
next look, at whatever the green then is, and two reds running are kept,
with the failed tests' names, and told. What passed is asked for at a
later look whatever the green then is, with nothing built again. One the
green is behind is the ref taken back from under it: that pass is given
up, kept in the record and told once, and asked for no more, the green
being weighed as any other inside the pace that pass began; a ref two
builders set out of order reads the same, and costs the Mac a build six
hours on. An ask
update-to-main refuses, or doesn't answer before a switch begins, is put
off and asked again at each look. A refusal may be for good, as of a
commit behind what the Mac now runs, and what passed is asked for ahead
of every newer green, so one whose refusals have counted six hours is
given up, kept and told with the why update-to-main gave, and the green
after it is built; each look that is refused says how far the count has
come. The six hours are of refusals: looks that asked nothing, as
with someone at the Mac all day, refused nothing, so the time from one
refusal to the next counts for an hour at the most. Six refusals at the
least follow the first, then, and no gap throws the count away: a Mac
asked only in bits, between a person's hours at it, gives the commit up
too, in days where one left alone gives it up in six hours. An ask that fails is
a switch that went back, and so is one whose daemon stops answering
after it said a switch began, which is the daemon reloaded under it: it
is asked once more, then kept and told. It builds nothing within six hours
of its last pass, its last move or its last red kept, at a green behind
the commit it last asked for, on battery, with less than 30,720 MiB free
under `/nix` or a memory level under 25, while a cargo runs or while
another build holds its lock.

It tells four things: a red kept, an ask kept or given up, a pass
given up because the green was set back behind it, each once, and a
node that doesn't answer where the machine has it read, once for each
read: after an ask that went through, and after each ask that said it
was switching and failed, of which a commit has two unless
update-to-main refused one having said so, which it doesn't write.
What it tells goes to the command the machine names, within a minute
and killed five seconds on where it doesn't end when told to, and what
that answers is kept beside the build's words. The telling is
judged by how the command ends, so a machine names one that ends
unsuccessfully where nothing was sent; `mycelium send` alone ends well
whatever its node answers.

An ask that went through started the node again, as one that failed
having said it was switching may have, twice, and a telling goes
through that node,
so one that didn't start would be told by nobody. A machine that names
a command in `jitsusama.mycelium-keeps-up.reads`, one that ends well
where its node answers, has the look run it once such an ask ends, and
again each ten seconds while the node doesn't answer, seven times in
all. Each read is given twenty seconds and killed five seconds on where
it doesn't end when told to, so the reads take a minute where each
fails at once, three minutes and twenty seconds where each hangs and
three minutes and fifty-five where each has to be killed; a telling of
a node that doesn't answer, which goes through that node, may take a
minute and five seconds more. What it found is a line of the record, which says whether
it came after an ask that went through (`asked`) or one that failed
having said it was switching (`switching`), and which is where a node
that didn't start is read; one that doesn't answer is said and told
too, for what a telling through it is worth, a read that ended as one
stopped at its limit does is told so, and a command that couldn't be
run is told as a node unread, with how it ended. A failed ask is kept
before its read, and one given up is told before it too, so a look
stopped while it reads forgets no failure and leaves no giving up
untold. That telling goes through a node the failed switch had only
just started again, so where it didn't end well it is made once more
after the read, which waited for the node, and no more. It isn't made
through a node the read found silent, unless the telling of that read
ended well, which is the most a look knows of a node having taken one;
a read that couldn't be run found no node silent. So a giving up whose two
tellings both failed, or whose node stayed silent and took no telling,
is in the record and the log alone, and so is one whose look was
stopped while it read: every look after it says nothing of it. The
second telling opens by saying that it is one, and its answer is kept
apart from the first's, as `<commit>.again.tell.log`, which the
commit's next giving up removes where it can. One that stays is said,
and so is a put-off that can't be removed, and neither ends the look
before the giving up is told. Nor does a record that can't be written
by then: the look says so, tells, and only then ends as any look that
can't write its record does, so such a giving up is in the log alone,
its line never written later. An ask that went through is kept before
its line of the record, and a record that can't take that line, or the
line of its read, ends the look only once the node is read and a
silent one told: so the ask is made once, and the read's line is
written before its telling, which may take a minute. Such an ask's
line is never written later either, and the looks after it say
nothing, the commit being asked for already. A look does nothing
whose ending it can't keep, read before it builds or asks without
making or changing a file: it builds nothing where it can't write
what it keeps of a pass or of a red, and asks for nothing where it
can't write what it keeps of an ask that went through or of one that
failed, since each would else be built or asked for again at every
look, the ask a switch of the system each time. It says which file,
writes one line of the record for it and ends the look, 69, at each
look until the file can be written. A file that could be written as
the look read it and can't be once the build or the ask has ended is
said, and ends the look the same way once the node a switch started
is read: an ask that went through has its line written, and the look
after asks for nothing while the file stays so; a failure is taken
as if none had been, its commit asked for again only once the file
can be written; a giving up, of an ask or of a pass under a green
set back, is told to nobody, since every look after would tell it
again. What is kept of an ask
put off is not read so, since one put off switches nothing: where it
can't be written its refusals count no further, which is said and
ends the look the same way. A wait that can't be remembered is a line
of the record at each look, and ends its look so too. And a log that
can't be written ends no look, which then builds, asks and tells with
nothing said of it but in the record's lines. What is held so
is a record or a log that fails by itself, as where a folder lies at
its name: on a volume with no room the giving up's own keeping fails
first, the look ends there, and the commit is asked for again once
there is room. A telling whose answer can't be written,
as where a folder lies at its name, is made all the same and its answer
kept nowhere, which the look says under the shell's own words for why;
nothing then says afterwards whether one that ended well was sent. A
read's words that can't be written are kept nowhere the same way, the
read made all the same. A build's or an ask's end the look before
either is run, saying which file: the shell runs no command whose
words it can't open a file for, and its ending would be kept as a red
check or a switch that failed. Such a look is told to nobody, at every
look until the file can be written, and is one line of the record,
which alone shows it where the log can't be written either; an ask so
held holds every newer green behind it. Whether a node that answers the read
can yet deliver a telling is unread: the telling's own ending says. A
telling that ends 124 or 137, as one
stopped at its limit does, is said as one that may have been sent, and
is made again all the same, so it may be told twice. The look
says that it asks before it does, since an ask may take
as long as a system's build and says nothing meanwhile.

The read says less than it may seem to. An ask that went through may
have moved nothing, as where the Mac was at the commit already, and the
node is read all the same. A failed switch is read from update-to-main's
line that it was switching, which it writes before anything switches: a
stop taken just after it switched nothing and is read as well. Where
update-to-main's daemon stopped answering after that line, the switch
may still run as the node is read, so a node that answers may be the
one from before it, and one told silent may only not have started
again yet; the commit's next ask reads again. A read that ends 124 or
137 is said as one stopped at its limit, though a command may end so by
itself. What answers is
whatever node holds the socket, and nothing reads which build it is.
And it is made once, by the look that asked: a look stopped while it
reads leaves no line, and a node that stops answering later is read by
no look.

The jobs and cores are all that bound the build. Nix's daemon runs it,
at the daemon's own priority, so neither `nice` nor launchd's background
type would reach it; they reach the look's own reading of the remote and
of the flake.

It builds only a commit the remote's main holds. The ref is a name
whoever may push to the remote can set to any commit, and a build runs
what its commit says, with no sandbox on a Mac that has none. So it
keeps main's commits, with none of their files, in `main.git` under its
state and asks whether the green is among them; one that isn't is a
wait, kept in the record. Commits kept without their files are a partial
clone, and git fetches by itself a commit such a clone is named and
lacks, so the look forbids that: a green off main is refused from what
is kept, and nothing of it is read.

## How a Person Holds It

`touch ~/.local/state/mycelium/keeps-up/held` holds every look until the
file is removed, and the ask of a look it is laid under: a look reads it
as it opens, before it asks and each time it reads who is at the Mac. A
build already running runs on, and what it passes is asked for once the
file is gone. `update-to-main pause` does not: the look's ask is a
person's as update-to-main reads it, and a pause refuses only the
follower's. A hold on a commit (`update-to-main hold COMMIT`) refuses
this ask as it does any.

The look can't tell a refusal that is the machine's, as that hold or a
call that is on, from one that is the commit's. So while such a hold
stands, each green is built, put off until its refusals have counted
six hours, given up and told with the refusal's own words, and the
green after it is built: no more than one build in six hours, as with
no hold, and a telling for each. The file above stops the builds too.
Nor does the count fall: refusals that were the machine's and days
apart, as seven calls that each met an ask, give a good commit up as
one refused for good is, and the green after it is built and asked for
in its place. A person takes a giving up back by removing `refused`
from the state, while no newer green has passed here and the green
hasn't been set back behind the commit, which gives its pass up: the
commit is asked for again at the next look. The file keeps an ask that
failed twice as well, so removing it has that commit asked for again
too, its count at nothing: a failure after it is a first, asked once
more, and each ask's words are kept over those of the earlier ask of
its number.

Two earlier builds of this, core a101f9b2 and 82437958, which no
machine ran, kept a time in `put-off` where this keeps a count. A Mac
taken back to either reads the count as a time and gives that commit up
at its next refusal. So lay `held` first, which stops every look that
opens after it, and wait while the log's last line is a look saying
that it is asking update-to-main, which it says before its ask and
follows with how the ask ended: one already asking writes the file as
its ask ends, up to two hours on. Then remove
`put-off` from the state, and remove `held` once the Mac runs the
earlier build. The builds before those keep no such file.

## What It Keeps

Under `~/.local/state/mycelium/keeps-up`, within mycelium's own state,
which a Mac's fence hides whole from a fenced command, so none can say a
green passed that didn't or lay a file there that git would run:

- `record.jsonl`, one line of JSON for each `start` and `end` of a build
  (the commit, when, how it ended, the minutes, the disk and memory it
  began with and the failed tests' names), each `asked`, each `read`
  of the node (what it came `after`, whether it `answers`, how the
  command ended and at which of its `reads`), each `waits`,
  once while it is the last, each `red` kept and each ask `refused`
  twice or given up, with whether its last ask said a switch began
  (`switch_began`);
- `logs/<commit>.<try>.log`, `logs/<commit>.ask.<try>.log`,
  `logs/<commit>.tell.log`, `logs/<commit>.again.tell.log`,
  `logs/<commit>.read.log` and `logs/<commit>.read.tell.log`, the
  build's words, update-to-main's, the telling's answer, the answer
  to a giving up told a second time, what the last read of the node
  said, which the commit's next read writes over, and the answer to
  what was told of that read, for thirty days;
- `cache`, Nix's cache for the build alone: the account's own is one a
  fenced command writes, and a flake or an evaluation laid there could
  have another check read in this one's place. Nix removes nothing from
  it, so the look makes it anew, whole, each thirty days, and the build
  after reads the flake's inputs again; its size on a Mac is unread;
- `cache-since`, whose age is the cache's: it lies beside the cache, so
  a removal stopped part-way is finished by the next look;
- `asked`, `passed`, `red`, `refused`, `put-off` and `waits`, a line
  each, which the next look reads. `passed` is asked for as it was
  kept, held again to nothing but a commit's shape and the green not
  being behind it: it lies where no fenced command writes, and
  update-to-main holds it to main and its signers before any switch;
- `main.git`, the commits of the remote's main, about 50 MB.

A look that finds the state, or anything one or two deep in it, to be a
link keeps and builds nothing, since a link in a kept file's place would
have the look write over whatever it names.

Apart from them, where any builder may write, is the lock,
`~/.local/state/mycelium-keeps-up/building`: a symbolic link whose
target reads `PID keeps-up COMMIT` while a build runs. A link is made
whole or not at all, fails where one stands and is read without opening
anything, so nothing laid in its place can hang a look. Nothing else in
this tree takes it yet; a builder on the Mac that would have one cargo
run at a time takes it the same way:

```sh
ln -s "$$ who COMMIT" ~/.local/state/mycelium-keeps-up/building
```

The look takes it from a holder the system says is no process, and from
any lock older than the three hours a build may run, and removes it only
while it still holds the look's own words. Two that find one dead
holder's lock in the same instant can both take it; the look's wait for
any cargo already running is what stands behind that. A lock whose
folder is a link is never made, since it would be made and removed
wherever the link names; that is read as the look takes the lock, and
not again as it removes it up to three hours later.

What it says at each look is in `~/Library/Logs/mycelium-keeps-up.log`,
each line under the time it was said.

## What It Doesn't Do

It tells nobody that it waits: a Mac on battery for a week, one a
fenced command holds by laying a lock or naming a process cargo, or one
whose ask update-to-main refuses, until its refusals have counted six
hours, says so only in its record and its log. It
judges no signature: it builds any commit the remote's main holds, and
whoever can put a commit there can as well have the host sign a merge of
it, so the signature is left to update-to-main, before anything is
switched to. It doesn't keep the Mac awake: one that sleeps under a
build goes on with it as it wakes. It holds no build for a call:
update-to-main refuses the ask during one, and the build runs beside it,
its pass asked for at each look after. It never asks again
for a green whose ask it kept, so a node a person moved back by hand stays
until the green moves. Its ask is a person's as update-to-main reads it,
so the switch itself doesn't wait for quiet a second time: the two
minutes are read as the ask is made, and a switch that takes ten minutes
to build may land under someone who came back. A check that fails for
the network's sake counts as a red, twice, as a failed test does. It
moves forward only: a green that passes here and yet breaks the node is
left only by a newer one, and the read of the node after a move only
says so, where a machine names one: it takes nothing back. And no check
here builds mycelium on a Mac, asks an update, reads a real node or
runs macOS's own `find`, `ln` and `readlink`, which
the lock rests on: the first Mac that takes it is where a look is read
whole.

[machines]: ../../docs/machines.md
