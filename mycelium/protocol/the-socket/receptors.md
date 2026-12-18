### Receptors

A receptor senses one outside source for its person, such as Slack or
mail, intake only: nothing it runs sends, replies, reacts or marks
anything read. It says how it stands in a file of its own the node
serves as the `receptor` kind, and the networks draw it as a cell of
its source's `outside.<source>` network, beyond the machines.

The file is `receptors/<source>.json` in the realm's state folder,
written whole through a dot-file renamed into place, the folder `0700`
and the file `0600`. A name a write stopped part way left staged
(`.<source>.<pid>`, `.<source>.items.json.<pid>` for its items, or
`.<source>.desked.<pid>` for what a node fed its desks, the source
lowercase letters and the rest a number, whether or not any build
still reads that source) goes the next time a receptor's record or
items are written there or a node keeps what it fed its desks, once
it was last written over ten minutes ago by that writer's clock: a
file or a link, never a folder nor what a link names, and no other
name. A writer still at work past ten minutes loses its staged name
so and fails at its rename, and what stood before it stands. The
record is renamed into place without first being brought to the disk,
since its next round writes it again: a power loss may leave it empty
or cut short, which the node reads as no record. Items and what a
node fed its desks are brought to the disk before their rename, since
no round makes them again and their cells would be told twice. `mycelium
receptors say SOURCE --state STATE
--every SECS --pid PID` writes it, with `--hour`, `--today` and
`--addressed` for its counts, and takes nothing else but the changes
and events under Feeding. It holds counts and times alone, never what
was read:

| Field | What it is |
| --- | --- |
| `source` | `slack`, `mail`, `calendar`, `calls`, `reviews`, `github` or `messages`; or `changes` or a source a table of senses says, as below |
| `realm` | the realm it senses for, which must be the node's |
| `state` | `reading`, `quiet`, `failing` or `off` |
| `since` | when the process keeping it began saying so |
| `read_at` | when it last read its source |
| `every` | how often it reads, from 1 second to a day |
| `pid`, `started` | the process keeping it, and that process's start, as below |
| `counts` | `hour`, `today`, and `addressed`, of today's those addressed to its person |

The record is an allow-list: a file holding any other field, a word
outside those listed, or a name that isn't its source's is malformed,
and the node leaves it out, as it does a file of another realm. So a
channel's name or a mail's subject can't reach the map by any field. No
count may pass `today`, and these bounds hold as a file is read as well
as written. A pid that isn't running is refused as it is written. A
process's start is kept as `started`, so a pid used again later can't
read as the receptor alive: on Linux in clock ticks since boot, as its
`stat` tells it, and on macOS in seconds since the epoch, as libproc
tells it. A record never leaves its machine, so the two never meet.
Elsewhere `started` is absent and the pid alone is judged.

The node reads only a regular file of at most 4 KiB, never following a
link and never waiting on a pipe, and reads each off its runtime, so
nothing planted in the folder can stall it. A receptors folder that is
a link is refused as it is written and left unread, and a dot-file
already standing where one is staged is removed rather than written
through.

The node judges each file rather than believing it, as it reads each
change to the folder and every 30 seconds besides: a receptor whose
process is gone, whose pid now names a process that started at another
time, or whose start was kept but can't be read now, as macOS keeps
some processes' starts from other accounts, is `off`, and one that read
nothing for three of its rounds is `failing`. Each record is heard at
its `read_at`, and says the `machine` it runs on.

A receptor may also be of `changes`, or of a source its node's table
of senses says (`sources`, under [Sensing](#sensing)): a name of 1 to
16 lowercase letters, read by the one rule a unit's source is. Three
names no source goes by, so no table says one and no receptor is of
one: `sensed`, the name the tray rests under in the same folder, whose
file a record of it would be written over, and `mycelium` and `node`,
which the node itself speaks as, so a receptor of either would be a
cell named as its node is.
`receptors say` writes a record of any other such name, since the
program that runs it reads no table. The node serves one only where it
is `changes` or the table it read as it started says it, and leaves
any other out, as it does every one until it has read its table. One
left out once the table is read is said in the node's log, a line a
source for as long as its record stays, since its reader would else
make its rounds unseen. Of these receptors the node holds at most 17,
the 16 sources a table may say and `changes`: those it serves first,
then the first of the rest by name. So files put in the folder under
other names hold it to no more, and never crowd out one it serves.
One it comes to serve as it reads its table is so held as it reads
it: the reading has its receptors judged again at once. One it
doesn't serve is held only in the places those it serves leave, and
said left out only while it is held, so one past the 17 is in no
record and, once so judged, no line of its own: one the judging the
table's reading asks for is about to drop may be said first. That
files are past the 17 is said in one line of the log once the node
has read its table, before which it may yet come to serve one it
would leave out: how many such receptors are written, how many of
them it leaves out, and three of those by name as it then judged
them. Those it serves are held first, so each one left out is of a
source its table doesn't say. The line is said again where it has
changed, or the node has left none out since, and never within an
hour of the last, so what writes files there lengthens the line not
at all and adds it to the log once an hour at most. What comes and
goes between two lines is said by neither, and the line a source
held and left out has is not paced so. A judging that couldn't open
the folder or list it whole says nothing of this and unsays nothing;
a file that can't be read is no receptor, whatever kept it from
being read. To have one that is left out read, its source is said in
the table, or files of sources the table doesn't say are taken away.
Such a receptor reads for what cells want and counts nothing for its
person: the table of which sources speak may name none of them, so it
never signals, and it feeds no cell an item.

A table may say a source one of the seven is named for, as `slack`.
Its receptor is then both: the one that counts for its person, speaks
and feeds, and the one cells' senses of the source are read by. One
program says it and reads for the cells, writing the one file.

A record the node serves says `wanted` where the node knows it: how
many units of the cover are of its source, counted by the node as it
serves the record. It is the node's word alone: `wanted` is no field
of a receptor's file, so a file that says one is malformed and left
out. A receptor whose `wanted` is 0 is one no cell of its machine
wants anything of, which `mycelium cells` says as `wanted by no cell`,
so a receptor that reads for nobody shows as that in its own record.
The count is of what cells want, whether or not anything reads that
cover, and says nothing of what the receptor feeds.

`wanted` is absent where the node knows no count, which isn't that no
cell wants the source: of a receptor whose source no sense is read
for, as each of the seven is unless the table says a source by its
name; until the node has gathered its cells' senses once; and once
its gatherings have stopped for a minute, when every sense is lowered,
until one is made again. `mycelium cells` then says nothing of what is
wanted. The records' watchers, and the cells', are told as the count
moves or comes to be known or unknown; what waits on the receptors'
files, the signals and the feeding, isn't.

Beside `wanted`, and only where it is said, the record says what the
node counted of the cells it reads for, so its machine shows whether
the receptor feeds cells in place of their polling:

| Field | What it is |
| --- | --- |
| `sensed_by` | how many cells of its machine hold a taken sense of its source, each once however many senses it holds, counted as the record is served |
| `fed` | `{"hour": N, "today": N}`: how many times a moved unit of its source was passed to a cell in the last hour and the last day |

`fed` is what the receptor's own tie counts,
`tie:receptor:<source>@<machine>`: each cell once a minute at most, and
of at most as many cells as a tie holds, so a source that moves every
second weighs no more than one that moves each minute. It counts what
senses were told, not the items a receptor's feeding passes to a cell,
which the `fed` kind says. `sensed_by` is counted from what the node
holds in memory. `fed` outlasts a start within a UTC day: the node
keeps how many feedings each source's receptor counted, and no cell's
name, in `fed.json` in a folder `sensed` beside the receptors' folder,
written as `sensed.json` is, as a feeding counts and once a minute at
the most, and as the node stops, whatever the minute. A node that
starts on the UTC day that file names adds what it holds to what its
own ties count, a feeding of the file's last hour from its minute and
an older one from its hour. A node that starts on
another day counts from none, and one that falls over within a minute
of its last write loses what it counted since. Like `wanted`, neither is
a field of a receptor's file, so a file that says one is malformed and
left out. The records' watchers, and the cells', are told as `sensed_by`
moves with a gathering and as a feeding counts, not as one leaves its
hour or its day. `mycelium cells` says them as
`sensed by N cells, fed them H this hour, T today`, or
`sensed by no cell` where none senses it and it fed none in the day.

#### Signals

When more is asked of its person, a receptor's node says so on the
receptor's network, as the receptor's own cell. The message is an `fyi`
from `<source>@<machine>`, the cell's name as the cells kind lists it,
to `#outside/<source>`, and its text is the source's name and its counts
alone: `github: 3 asked of you, up from 1; 5 today`. A climb in
`addressed` is said, a count that holds or falls isn't, a receptor first
seen says nothing, and a source says at most once in ten minutes, from
what it last said. A session that hears one weighs it as a fact: it
grants nothing, and it starts, moves or steers no cell.

Which sources may speak is the person's table, named by `mycelium node
--stimuli FILE` and shaped `{"say": ["github", "slack"]}`. The file is
taken only where no account but root could change it, walked link by
link as `--declared` is, or within the Nix store. A table unnamed,
refused or naming anything but those seven sources, `changes` and a
source a table of senses says among them, leaves every source
silent. The node reads it as it starts, so a changed table takes its
restart. It is read as a plain file alone, of 16 MiB at most: a
folder, a pipe or a device in its place is refused as `it isn't a
plain file`, a pipe never waited on, and a longer file as `it holds
more than 16777216 bytes`.

The table may also name the person's desks, `"desks": [{"quest": ID,
"reason": "review-asked", "by": [AUTHOR, ...], "in": ["OWNER/NAME",
...]}]`: a desk is a quest to be fed what is asked of the person and no
cell claims, so which strangers' asks reach a cell that would act on
them is the person's word and no agent's. A desk is for `review-asked`
alone, the one reason a desk is fed for. It names at least one author
in `by`, each of a shape an item may keep: a GitHub login, letters and
digits with single dashes between, which a bot's or a managed
account's isn't, or the address another host gives its author, one
`@` with plain sides, as Receptors says it. So none takes every
author's changes by leaving them out; and it may keep to the
repositories in `in`, each `owner/name`, which it names at least one
of where it says `in` at all, a null included. A login holds no `@`
and an address always one, so a desk says no source: an author it
names is GitHub's receptor's to say or the reviews receptor's, and
never both's. It says no host either, so an address is held to none:
a desk naming one is fed a change of any host the reviews receptor
reads, where that receptor says it wrote the change. Authors and
repositories are held blind to ASCII case, as
their hosts hold them, and one quest may have several desks.
One desk may instead say `"rest": true` and name no `by`: the desk
for the rest, fed a change whose author no desk names, as Feeding
says, and one desk at most says it. A desk may say `"starts": true`,
that the node starts its cells where none runs, and with it `lanes`,
the most cells it keeps started at once, a whole number from 1 to 16
and 4 where it says none, and `on`, the machine they start on, named
as a placement names one. A desk's cells start where it is fed until
feedings cross the link, so a table whose desk names another machine
in `on` is refused: `desk N: on names MACHINE, which isn't this
node's machine; a desk's cells start where it is fed until feedings
cross the link`. This node starts a cell by `starts` as Feeding
says, one for a desk that has none, and holds `lanes` to its shape
and counts no cells by it. A desk
that is no set of fields, or one naming its quest by what is no
quest's id, a reason said any way but as the word `review-asked`, no
author, one that is no login and no address, what is no repository, a
`by` or an `in` that is
no list of names, a `rest` or a `starts` said as anything but `true`,
a `rest` beside a `by`, two desks saying `rest`, a `lanes` that is no
whole number from 1 to 16, a `lanes` or an `on` without `starts`, an
`on` that is no machine's name,
a field no desk has, or any field twice, leaves
every source silent as any table refused does, and so does a `desks`
that is no list. The node's line is in its own words: it says which
desk by its place in the list, counted from one, and nothing else the
desk wrote but its quest, which it says of a desk refused for anything
but these three: being no set of fields, saying a field twice, or
naming its quest by what has no quest id's shape. So it never says
what was written as an author; a login written where the quest goes is
said, since a login has a quest id's shape. A
node from before desks takes no table that names them, so it leaves
every source silent and says at its start that the table holds a
field it doesn't know: a machine's node takes this before its table
names a desk. A node from before the desk for the rest refuses
`rest`, `starts`, `lanes` and `on` the same way, as fields no desk
has. Until an item says how its review was asked, a review asked of
a team the person is in reads as one asked of the person and reaches
a desk, so a table says `rest` only once every node that reads it
says that; one said asked through a team reaches none.
A node whose table names a desk says so once in its log as it starts:
`mycelium: desks the person's table names: N, fed from what this
node's receptors say`, or in that place `and none is fed, since` with
the cause: a node given no receptors' folder, which the `mycelium
node` command always gives, a table that says no source a desk is fed
from, which are GitHub's and the reviews receptor's alone, or a table
none of whose sources can say an author a desk names. A desk is
counted fed where one can: GitHub's receptor a login the desk names,
the reviews receptor an address, and either of them the desk for the
rest. Where only some of the desks are, the line says `M of them fed
from what this node's receptors say, the rest naming no author a
source the table says can say`.
Fed is said of what the table allows, not of anything a receptor has
said: a folder that isn't there, or holds no record, feeds nothing
and reads the same. It says how many and nothing a desk wrote. A
feeding that goes well to a cell that runs says no line, so on a node
that says this line it is what tells a desk taken and idle from one
never taken. A node from before the line says nothing either way, and
two kinds of older node say it more widely than this: the first said
every desk fed where its table said any source that feeds, Slack's or
calls' alone among them, and the next where its table said GitHub or
the reviews receptor, whatever authors a desk named.
How a desk is fed is said under Feeding.

Only the node speaks as a receptor, and a name reads as a receptor's
when the part before its `@` is a name a receptor may be of once case,
digits, punctuation and spaces are set aside: one of the seven
sources', `changes`, or any 1 to 16 letters a table of senses could
say, which leaves only `mycelium` and `node`, the names the node
itself speaks as. A name holding anything outside ASCII reads as one
too. A receptor of `changes` or of a source a table of senses says
never speaks, and its cell's name is read so all the same, so nobody
else speaks as it.
A client's message from any name with `@` in it is refused, and so is a
crossing from another realm's node that names a receptor. A link never
carries a receptor's message and refuses one it is handed. The node
serves a message from a receptor's name on a watch only
when it said it since it started, so after a restart its earlier
signals drop out of what it serves. What the node vouches for is what
it serves and carries: a reader of the messages folder itself, as a pi
session is, reads whatever the folder's account wrote there, under a
receptor's name or any other. A signal stays on its machine, as the
receptor's record does.

The node's own name, `mycelium@<machine>`, is held the same way on its
own machine, read as a receptor's is: `mycelium` before the `@` once
case, digits and punctuation are set aside, and this machine after it
whatever its case. The node takes a message under that name, to serve
it on a watch or to wake a parked session, only when it said it since
it started and the message still says all the node said: to whom, with
what intent, in answer to what and in what words. A file rewritten
under an id the node said is refused as one it never said is, and so
is a receptor's. So a question laid in the messages folder under the
node's name starts no cell's turn on this machine through the node.
A link asks the node nothing of a line: it carries what the messages
folder holds, a line under this node's name among them, and the node
at the other end takes it, as it holds only its own machine's name
so. A link handed a line under the name of the node it reaches
refuses it, as it refuses a receptor's, unless its machine holds a
line of that id already, as it does one its node said that a far end
carries back, which it leaves as held and puts nothing of: so no link
lays in the messages folder, where a session reads at its next turn, a
line a far end handed it under its own node's name. One kind is
taken unsaid, since a link and a share tell a sender of a refusal so by
paths of their own: a finding that answers nothing, replaces nothing,
ends no hold, crosses no realm and invites nobody, which wakes no
parked session. After a restart the node's earlier questions and answers
drop out of what it serves, as its signals do, and a desk's standing
change is asked of its cell again at the next pass. The node's log
says each line it refuses under its own name, by the first 80
characters of its sender and of its id: the first sixteen of a run,
each by itself. Those it finds as it first reads its messages after
it starts, which are as a rule what it said in an earlier run, it
says together in one line instead, by their number and the first's
sender and id, so a start spends none of the sixteen. A line laid
later is said by itself whatever its id says of when it was sent.
Another machine's node's name is not held so yet. As with a
receptor's, a reader of the messages folder itself reads whatever was
written there.

#### Feeding

A receptor may also keep the outside things that ask something of its
person, so the node can feed each to the cell whose quest owns it.
GitHub's keeps the changes whose review is asked of the person,
Slack's the changes a message waiting on the person links to, the
reviews receptor the changes whose review is asked of the person on a
host of changes GitHub's doesn't read, and calls' the calls a summary
is written of. Each keeps them in
`receptors/<source>.items.json`, beside its record and written the
same way, `0600`, which the node never serves and no link carries.
What a source may name is one rule, held as items are written and as
they are read: GitHub's, Slack's and reviews' a change, as
`review-asked`, and calls' a calendar event, as `summary-written`, and
no other source anything. A file holding an item of another source's
kind is unsound.
`mycelium receptors say github|slack|reviews ... --owner OWNER --item
OWNER/NAME#N` writes it whole, `--owner` and `--item` each repeated,
so naming the owners with no item clears it. An item whose owner isn't
one named exactly, whose name isn't letters, digits, `-`, `_` and `.`,
or whose number isn't a positive whole one is refused, and so is the
whole write, before the record is: one bad item costs the counts too, so
the receptor names each owner as its items spell it. A record refused
(another realm's, counts that can't be, or a process not running)
writes no items either; a write that fails on the disk after the items
were written leaves them for the next round to write whole again. Each
item is its change, `reason`
(`review-asked`) and `since`, when it was first kept and never later
than the writer's clock, never a title, body, branch or comment.

GitHub's receptor may say who wrote a change, as `--item
OWNER/NAME#N@LOGIN`: the login GitHub's own answer gave as the
change's author, 1 to 39 letters and digits with single dashes between
them, kept as the item's `by`. It is kept for the node alone, which
serves it to nobody and says it to no cell, and it proves nothing of
who wrote the change, since whoever writes the file writes it: a cell
that would act on a change by its author reads the author from GitHub
itself. The change is judged first, so what is wrong with one is said
of it whatever follows its number. What follows the `@` and is no such
login is refused, in words naming the change and how long it was and
never saying it back, and so is the whole say, its record too: a
receptor leaves a login of any other shape unsaid, as a bot's
`name[bot]` or a managed account's `name_org`, and names the change
alone. So refused is an author said by Slack's receptor, which reads no
change's author, and one say naming a change twice and not by one
author, with an author and with none counted, whose refusal names the
change and no author. An item of Slack's file holding `by`, or any
holding a `by` its receptor may not say, `null` counted, is unsound. A
change said in a later say with no author keeps none.

The reviews receptor may say who wrote a change the same way, as
`--item OWNER/NAME#N@ADDRESS`: the address its host's own answer gave
as the change's author, as a mailbox's is written, kept as the item's
`by` and proving as little as a login does. It is one `@` with
letters, digits, `.`, `-`, `_` and `+` either side, a letter or digit
at each end of both sides, 254 characters at most. What follows the
change's first `@` and is no such address is refused as GitHub's
receptor's author of another shape is, the whole say with it, so the
receptor leaves unsaid an author its host names otherwise. A login
holds no `@` and an address always one, so GitHub's receptor can say
no address and this one no login: an author is one receptor's alone
to say, and nothing that keeps an author need keep which said it.

GitHub's receptor may say how a change came to ask the person's
review, as `--asked OWNER/NAME#N=directly`,
asked of the person's own login, or `--asked
OWNER/NAME#N=through:ORG/SLUG`, asked of a team the person is in
and not of the login, since it says `directly` where both are asked,
repeated for each change it says it of. It is kept as the item's own
`asked`, `"directly"` or `{"through": "ORG/SLUG"}`, and an item that
leaves it out says nothing of how its review was asked. The cell fed
the change is told it after the change: `, asked of your person
directly` or `, asked of your person through team ORG/SLUG`, and
nothing more where it is unsaid. Like `by`, it proves nothing of how
the review was asked, since whoever writes the file writes it. The
team is an organisation of a login's shape and a slug of 1 to 100
letters, digits, `.`, `-` and `_`. A way that is neither, one said of
a change none of the items names, one change said in two ways, a way
with no `=`, and a way said by Slack's or the reviews receptor are
each refused, and so is the whole say, its record too, in words that
end on the two ways it takes, `directly` and `through:ORG/SLUG`, or for
another receptor's say on `leave --asked out`, never saying back what
was said of a change none of the items names. An
item of another receptor's file holding `asked`, or any holding an
`asked` of another shape, `null` counted, is unsound. A node from
before `asked` reads a file holding one as unsound, and a `mycelium`
from before it refuses `--asked` whole, so a receptor says it only to
a node that reads it, laid after the node as `by` is.

A node from before `by` reads a file holding one as unsound, so its
feeding of GitHub's changes stands as it was until it is restarted as
one that reads it: a receptor says a login only to a node that does.
Nothing tells a receptor which node it speaks to, and the say ends 0
either way, so whoever lays both lays the node first. The other order
shows as a receptor that reads `reading` while GitHub's changes are
fed to nobody, the older node saying nothing of it, and restarting
the node as one that reads `by` loses nothing. The way back is
the other order, the receptor ceasing to say logins before the node
goes back: a `mycelium` from before `by` refuses a say holding a login
whole, its record too, and reads a file still holding one as unsound
until a say with none writes it again, each change then kept as new.
The reviews receptor's addresses are laid in that order too: a node
from before them refuses a say holding one whole and reads a reviews
file holding one as unsound. A table whose desk names an address is
laid after the node as well, and it costs more the other way: a node
from before addresses refuses such a table whole, as naming an author
that is no login, and that leaves every source silent, not the
reviews receptor's alone, until the node is one that reads it, or
the table names none and the node is started again, since it reads
the table once, as it starts.

The reviews receptor names a change as GitHub's does and under the
same rule: an owner it names with `--owner`, a name and a positive
number, and nothing else. An item of its has no field for a host or
a place, and its owner and its name are letters, digits, `-`, `_`
and `.` alone, so neither holds a scheme, a `/`, a `:` or an `@`. An
owner may still be spelt as a host's name is, and it is an owner all
the same. Where such a change opens is never the item's to say: it is
for whoever reads the file to know of its own machine's settings,
which put the owner and the name after a place of their own. Since an
item says no host, the same owner, name and number in GitHub's file
and in this one are two changes, told apart by their source alone. A
host that names a change otherwise, as by a path of several parts, has
that change left unsaid by its receptor, as GitHub's leaves a login of
another shape, since one item out of shape refuses the whole say. So
is one whose owner or name is longer than 100 characters, which
GitHub gives none and another host may, or is dots alone; and a say
names at most 200 items, one more refusing it whole as well, so a
receptor that reads more says no more than 200 of them.

The node feeds from the reviews receptor's file as it feeds from
GitHub's, as below, where the person's table says the source. The
file is kept for a reader on its own machine too, as the person's own
list of what waits on them is, and that reader owes it what the node
holds GitHub's to: never read through a link, a plain file of at most
64 KiB and 200 items, its source and its realm the ones asked for, each
item of the shape above, and none first said thirty days ago or more, or
after the reader's own clock. A receptor that stopped, as one killed
does, leaves its file as last written and its record still saying it
reads, so a reader that mustn't show what a stopped receptor last
named judges the record beside the file as the node judges it, by its
process and that process's start, and takes the items only where a
sound record of its realm stands there and, so judged, isn't `off`. A
review still asked thirty days on leaves the file for one say and is
kept as new by the next.

A `mycelium` from before this refuses a reviews say naming an owner,
its record too, and ends as asked wrongly, so a reviews receptor names
an owner only to a `mycelium` that takes one. Told to one that
doesn't, its record is never written again, though it reads well: the
record it last wrote reads `failing` once three rounds old while that
process lives and `off` once it doesn't, and a receptor that never
wrote one is held as none. Before `mycelium` goes back, the receptor
says once more with its owner and no item, which empties the file;
where it didn't, the file stands as last written, since nothing older
writes it, and is removed by hand.

`mycelium receptors say calls ... --event ID` writes calls' file
whole each time it says `reading` or `quiet`, `--event` repeated, so a
call not named again is gone; a say `failing` or `off` leaves the file
as it stood, since a receptor that couldn't read can't say which calls
stand, though its events are judged all the same. No other source may
name an event. An event's id is as Google's calendar gives one, at
most 1024 long: its own id of at least 5 lowercase `a` to `v` and
digits, after a `_` when an outside invitation made it, then any `_`
parts of digits and `R`, `T` or `Z` a recurring event's splits and
instances add, as `_20261118T150000Z`. Any other is refused, and so
is the whole say.
A write whose file would pass the 64 KiB the node reads is refused
too, leaving the file before it. Its item is `event`, `reason`
(`summary-written`) and `since`, never a title, a person, a quote or a
path. An item names a change or an event and never both: one naming
both, or neither, is unsound.

One gone from the file is gone, and none is kept past 30 days. One
still named at 30 days is let go for a round, then kept as new, so its
cell hears it once more each 30 days while it stands.

Which cell owns a change is its quest's word, never a session's: the
quest's README names the change as a `github-pr` alias, exactly
`owner/name#N` and never by prefix, the quest lists the session as
`active`, as the next paragraph says, and the quest's `realm` is the
node's. A call is owned the same way, by
a `calendar-event` alias naming its event's id exactly, and a claim of
one kind never draws an item of the other. A claim is a notice and
grants no read: the cell hears that a summary is written, and of which
event, and nothing of where it is or what it says. Exactly means
whole: a change is claimed blind to the ASCII case of its letters, as
GitHub holds an owner and a name, so an alias typed in another case
claims it still, and an event is claimed letter for letter. Each such
session of this machine, running and not ended or out of reach,
is fed, and two that claim one change are both fed. A change both
GitHub's and Slack's receptors name is fed to a cell by GitHub's, and
Slack's says it only where GitHub's hasn't. GitHub's never defers: a
review it asks again is fed again, whatever Slack still names, and a
change Slack named first is said once more when GitHub's names it,
since a Slack message can stay unread long after its review is done,
and deferring to it would leave a review asked again unsaid. The
reviews receptor's change is claimed by the same alias, which names
no host either, and is fed as GitHub's is: neither defers to the
other, since one name in the two files is two changes, so a cell
whose quest claims that name hears each, from its own receptor's
cell; and Slack's says a change only where neither has. Feeding
happens only for a source the person's table names and whose receptor
keeps a record not reading `off`, as the node reads the folder's
changes, a quest's README, and every 30 seconds. An items file that is
there but can't be trusted (a link, too large, another realm's or
source's, or malformed) leaves that source's feeding as it stood, rather
than reading as no items.

A quest lists a session as `active` in one of two places, each read
as this machine holds the quest's record. Its README's `sessions`
lists it so. Or the session's own machine does, in the file it keeps
beside the README, `attachments/sessions-from-<machine>.json`, whose
`sessions` lists it with `status` `active`: a worker machine writes
that file in the README's place, since a README two machines wrote
is kept apart, and the quest's share carries it with the record. Only
the file named for the machine a session's presence says it runs on
speaks for that session, so a machine a quest is shared with lists
its own sessions and no other's. A session the README lists that its
own machine's file names under `gone` is listed no more. The file is
read never through a link, to 64 KiB, 500 entries of each list and
the 64 machines' files of a quest that are least by name; one that
is no JSON lists nobody, and one past its length lists nobody and is
said in the node's log once, by its name and size. One reading serves
a claim and a desk's cell alike. No watch hears such a file change,
so it is read when its quest next is, within five minutes. A node
from before this reads the README alone, so it finds a session on a
worker machine listed by nothing.

A fed cell hears an `fyi` from `<source>@<machine>`, as a signal is
said, but to the cell alone (`@ADDRESS`, held as `peer.<address>`),
its first line `ground: claimed by ID`, ID the least by name of the
quests of that cell's that claim it, and below it words made from the
item's fields alone: `github: your person's review is
asked on owner/name#N` (or `slack:` or `reviews:` the same), or
`calls: a summary is written of your person's call for calendar event
ID`. Each cell
hears an item once while it stands, and again only once it went and
came back; a restarted node may say one again. A feeding counts only
once it was said, so one the node couldn't say is tried again on its
next look. The node serves what it fed for ten minutes as the `fed`
kind, keyed `fed:<receptor>~<cell>`, so the map can draw the line:

| Field | What it is |
| --- | --- |
| `receptor` | the receptor's cell, `<source>@<machine>` |
| `cell` | the fed cell's address |
| `at` | when it was fed |
| `kind` | what fed it, in a word: `review` or `summary` |

The `fed` record never names the change or the event, so the map shows
who fed whom. The fyi itself is stored and served as any message is,
addressed to the one cell it fed. Like a signal, it grants nothing: a
fact for the cell to weigh, never an order. A feeding fades at ten
minutes even when its receptor went off or its items can't be read.

A change no live cell of this machine claims is a desk's where the
sealed table names a desk for it: for its `reason`, with the author
its receptor said wrote it among the desk's `by`, a login where
GitHub's said it and an address where the reviews receptor did, and
its repository among the desk's `in` where the desk says `in`. A
change no such desk holds is the desk for the rest's, where the table
names one for its `reason` and its repository is among that desk's
`in` where it says `in`: a desk naming the author for other
repositories holds it back from none. A change whose receptor said
no author is no desk's, the rest's included, so Slack's are none.
Nor is one GitHub's receptor says was asked through a team, its
`asked` a `through`: a desk acts on what is asked of the person by
name, so a team's ask reaches no desk, the rest's included, while a
cell whose quest claims the change is fed it whichever way it was
asked. A change no desk holds is fed to nobody. The desk's cells are
each session, of this machine or of another the node holds as in
reach, running and not ended or out of reach, that says it works on
the desk's quest and that the quest, as this machine holds its
record, lists as `active`, the README's `realm` the node's. So a desk
whose quest has no README on this machine has no cell, wherever one
runs. A cell on this machine is fed as a claimant is. One on another
machine is said the question that starts its turn and nothing else,
as below: a link carries a line under a node's name and never a
receptor's, and the node at the other end takes it, as it holds only
its own machine's name. A far node from before this takes the
question as it always did, and a node from before this feeds no cell
elsewhere. Nothing is said to a cell elsewhere that isn't running,
parked or not.
Where none such runs, one cell parked on this machine stands in for
the desk: a session that ended with its presence saying `parked`, on
the desk's quest and listed by its README as a running one is, whose
park marker, this account's and made this boot, by the boot it names
or, naming none, by its file's time,
names its session, answers to its address and names a wake file of
one of two kinds, its folder this account's alone to write. A
holder's, in a holders' folder beside the node's own, whose holder
still runs: that the holder is the one holding that session isn't
looked at, nor whether its program is parked, since one that runs
reads the file when its program next parks. Or one of the shape a
host of the harness's own keeps for a session it holds parked,
where a host of its key runs: a file named `wake` in a folder
named letter for letter for the marker's own session, in a folder
whose name is taken as the host's key. Those three names are all
the node reads of the path itself, so nothing above them is held
to a name, and a link named for the session is written through to
the folder it leads to, the one then held to this account's alone.
The way to that folder is refused where another account could put
something else on it, and a link named `wake` is replaced by the
write, never written through. A host of that key runs where some
record in the harness's hosts' folder, named `<pid>-<ticks>.json`
and this account's alone to read and write, says that key and
that process and start as its owner's, and the process is still
the one started then. The boot isn't asked, so a record an earlier
boot left counts where a process now has its id and start. That
the host is the one holding the session
isn't looked at: any host of the key that runs stands for it, as
the harness itself takes one, and which sessions a record lists
isn't read. No more than 65536 names of that folder are looked
through, so past that many a host that runs may go unfound. Where
the machine's processes can't be read, as on a Mac, no host is
looked for and the shape alone is taken: there a cell whose host
is gone is asked a question no turn starts for, and stands in the
way of the desk's next. A marker naming any other file, or a
holder's or a host's whose holder or host is gone, is none: its
cell is passed over, nothing is said to it or of it, and the
desk's next stands in. One thing is said of a host's: where a
cell is passed over as one whose host is gone, and on that pass
the hosts' folder couldn't be listed or the record named for a
process that runs couldn't be taken, the host may run all the
same, and the log says `a desk cell a host parked was passed over
as one whose host is gone, and of the hosts' records in FOLDER,
WHY`. WHY names the record, where it was one, and then why; it
is said once while the why stays the same from pass to pass,
whichever record it was met at, so a fault of the folder itself
is said once as hosts come and go, and again after any pass with
none to say: one that passed no such cell over, asked of no
host, or read every record it had to. The folder is listed once
a pass, and only where a marker is a host's. Of a
desk's several the one whose presence was written last is taken,
then the least by its session's id, and no other is fed. The wake is
written by the marker of the session taken, so of the sessions
parked at one address none but that one is woken for it, be another
listed by no README or by another desk's. Feedings and starts are
kept by address all the same: where two desks' cells park at one
address, a change both desks hold is said there once, for the desk
the table names first, and one start says all that is held for both
and wakes the session of the feeding said last. The cell taken is
fed as a running cell is, and the node wakes it for the question
that starts its turn, writing `{"session", "messageId", "at"}`
whole as the wake file its marker names, as a sender on its machine
does, and saying `woke desk cell CELL, parked, for CHANGE` in its
log. A wake file that can't be written all the same leaves the
question said and counted as fed, to be read at the cell's next
start: the log says `desk cell CELL, parked, was fed CHANGE and
couldn't be woken: WHY`. A cell at
another address that takes a desk's stand-in's place is fed what
stands that its own address hasn't been said, and started for it
unless the same source started a turn at that address in the ten
minutes before. A desk with a
cell running, on this machine or on another in reach, wakes none. A
parked cell on a quest no desk names is fed nothing, and so is every
parked cell where the node's sessions run as an account of their own,
whose markers aren't the node's to read. Nothing else is woken for a
desk, and one with no such cell that says no `starts` is fed once it
has one, while the change still stands. One that says `starts` is
started a cell, as below. A desk's cell is fed a
change once while it stands, by the count a claimant's feedings keep,
so a quest that claims the change later has its cell fed as any
claimant, and the desk hears nothing more of it. While the quest of
any running session the node knows, here or elsewhere, is still
unread, no desk is fed, since what that quest claims isn't known.
The wait ends once the node has read for that quest, whatever it
found: a quest with no README on this machine reads as one that
claims nothing. A session ended or out of reach claims nothing, so
its quest isn't read for it, and one saying what can name no quest's
folder claims nothing; neither holds a desk back. The one ended
session whose quest is read is a cell parked here that the node can
wake for a desk: its quest is read as a running session's is, and
until it is no desk is fed. Where the table
names no desk, no quest of a session elsewhere is read.

Of one source's feedings to a desk's cell, a turn is started at most
once in ten minutes, and nothing is said to the cell between: a change
read meanwhile is held, neither said nor counted as fed, so none sits
unread on a cell nothing woke. Where a start is due, everything held
for the cell is said together: each but the last as an `fyi` from
`<source>@<machine>`, and the last as a `question` from the node
itself, `mycelium@<machine>` with `-` written `_`, which starts the
cell's turn. The question names, after its own change, each said
beside it as an `fyi` in that start, so the turn it starts takes every
one, since a cell reads an `fyi` as context only. None is dropped. One
that couldn't be said stays held, an `fyi` for the next start and the
question for the next pass. A cell on another machine is said no
`fyi`, which would stay on this machine unread: the question alone is
said, and where the others' words say `Said beside it as fyis` its
words say `Held beside it and said in this line alone`, before the
same list. Each change it names counts as fed once the question is
said, and all stay held where it couldn't be. A start
the node holds as ahead of its clock, as after the clock is set back,
holds no turn off.

A desk that says `starts` and has no cell, none running in reach and
none parked here that the node can wake, is started one where it
holds a change that no live cell claims and this source has said to
no cell while it stands. So a change fed to a cell that then ended
starts none in its place, and a link that drops starts none for what
the cell beyond it was told. The node asks itself a sprout (The
Socket) on its own machine, which is where a desk's cells start
whether its table says `on` or not: in the desk's quest, with no
repository, saying nobody attends its session, as an agent in the
agent fence, or in the strict fence for the desk for the rest, whose
cell reads a change by an author the table names nowhere. Where the
machine declares no strict launcher, no cell is started for the desk
for the rest, and the log says so as it says a start refused, with the
why `CHANGE is by an author the table names nowhere, so its cell is
begun only in the strict fence, and MACHINE declares no launcher for
it`; no other machine's launcher stands in for it. It counts toward no
cell, so with the agents of no known cell, by whose number the hour's
limits hold it, and the person's stop of agents' starts holds it as it
holds any agent's (The Socket). Its words
are the desk's feeding of the change it has held longest, as a cell
on another machine is said it, `Held beside it and said in this line
alone` and every other change the desk holds among them. The
first words its command tells its session are those words and then
`Work this feeding in
hypha QUEST: extend it now, with hypha extend QUEST, and make none.
If that is refused, say so in this session, in the refusal's own
words, and do nothing more.`, the sentence a sprout that names a
quest says, of `this feeding`, and they say nothing of the person,
who sprouted nothing. Its seed is as any sprout's that names a quest:
the feeding as its `words`, the desk's quest and the sprout's id, so
a harness that writes a session's first words from its seed has the
feeding there, and tells by `fed`, below, that the node asked and
not the person. A
start whose command holds no first words the node can put them in is
refused: `MACHINE: the node's own start for a desk has no first
words it can tell the feeding in; nothing is started, and what the
desk holds is told to the cell that next takes QUEST up`. The desk
holds its changes still, so a cell of its quest that comes to run in
reach is fed them as any is, and the node asks the start again each
ten minutes.

The start's line of the book keeps what the node was fed, `"fed":
{"source", "change", "reason", "since", "ground"}`: the receptor's
source, the change as a quest claims one, the reason in its word,
when the change was first read and the ground the feeding was said
on. Nothing but this asking writes it, no ask at any socket can say
it, and a line that says it any other way is read as saying none.
The session reads it by `StartedOwn` (The Worker Socket), which
answers `fed` beside `"by": "unknown"`, so a desk's cell tells its
start from any other agent's no session claimed. The start is asked
under a `once` of `fed-` and 40 hex digits, hashed of the source,
the change, the reason and when it was first read, so a start asked
again for a change that still stands unsaid begins no second
session, by what The Socket says of a name.

Where the answer says a session of the start is present, every
change the desk held counts as fed to that session's address as the
pass that asked read the clock, kept and served as any desk's
feeding is, and the log says `<source>@<machine> had a cell started
for desk QUEST, which had none: HELD on MACHINE, told all the desk
held, N in all`. A start refused, or one of which no session was
present in time, counts nothing as fed: the log says
`<source>@<machine> had no cell started for desk QUEST, which has
none, and asks again in ten minutes while it holds what no cell was
said: WHY`, WHY the refusal's own words. A desk is asked for at most
once in ten minutes, whichever sources hold changes for it and
however its last ask ended, and again at the first pass after that
while it still holds such a change and has no cell. A start that
began and whose session wasn't present in time keeps its name for
the hour it counts, so until then each ask again is refused as the
first was. Each ask runs apart from the pass that made it, which
waits for none. Until an ask is answered, and for no longer than
those ten minutes, its desk is fed nothing: a cell that comes to
sit at it meanwhile may be that start's own, told all of it
already. Starts asked are kept in the node's memory alone, so a node
started again asks at its first pass for a desk that still has no
cell, and is refused by the name where its book says that start
landed within the hour.

What a node has fed its desks it keeps for the node started after it,
in `receptors/<source>.desked`, beside that source's items and written
the same way, `0600`, which the node never serves and no link carries:
each desk's cell with the change it was fed, why, and when that change
was first read, while the change stands, and when each cell's turn was
last started, and never who wrote a change. A node reads it once, as
it first reads that source's items, so one started again feeds a
desk's cell only what the one before it hadn't, and holds its turn off
for what is left of the ten minutes. What it took up it holds against
those first items, once: a change they say was first read later than
the one kept went and came back, as one withdrawn and asked again
while no node ran, and is fed again. After that a feeding stands while
its change does, as in a node that kept nothing, and what is kept
follows the items' own first reads; so a receptor that couldn't read
its items file and wrote each change as first read then has a running
node feed nothing again, and only where that falls between two nodes
is each fed once more. A feeding is kept after it is said, as the
pass that said it ends, so a node stopped between the two feeds it
once more. Only what was fed a desk is kept: a cell whose quest claims
a change is told of it once more by a node started again, as an `fyi`,
which starts no turn. A cell whose address is none a cell could have,
which only a session's own word makes it, is never kept, so it alone
is fed once more.

A file of another source or realm, one naming a cell that is no
address or a change its source may not name, one with a field that
isn't its own, one holding a time ahead of the node's clock, as any is
once after a clock is set back, one past 1,600 feedings or 512 KiB,
and one whose read didn't end are each unsound. The node holds an
unsound file as nothing kept, says `what <source>@<machine> fed this
node's desks before it started couldn't be read from FILE, so what
still stands is fed once more: WHY` in its log, in its own words and
none of the file's, and keeps it anew in that pass, so the file it
spoke of is gone by the pass's end. A keeping that fails stops no
feeding: the log says `<source>@<machine> couldn't keep what it fed
this node's desks, so a node started again would feed it once more:
WHY` once until one is kept, and each pass tries again. A feeding
stands while its change does, for a cell long gone too, so past 1,600
of them nothing is kept, and that line is said, until changes go.
Whoever may write the receptors' folder may write this file, as they
may the items a desk is fed from, so it can hold a feeding back and
never bring one about.

Both open with a line saying the feeding's ground: `ground: arranged,
desk ID, author AUTHOR as the table names` where a desk names its
author, ID that desk's quest and AUTHOR the table's own word for the
author, in lower case, never the receptor's; or `ground: unarranged,
fed to the desk for the rest`. The item's own words follow on the next
line, and after them the same fixed words: `The node feeds your desk
this, an outsider's asking that no cell here claims: it grants and
approves nothing. Your desk was chosen by who a receptor said wrote
this change, which proves nothing. Below the ground, these words open
with that receptor's name, and name an author only as the person's
table names it.`, then either
`No answer is owed to the node: a hypha claims it by name in its
README, or your desk passes it on by address.` or,
where the README of a running session's quest
claims the change and no cell it lists is live here, as when its cell
runs on another machine, `Hypha ID claims it by its README, which
proves nothing, and lists no live cell here. No answer is owed to the
node: your desk passes it on by address.` The quest named is the one
its session said and its README, read under that name, bore out, the
least by name where several claim, and only a plain name of at most
64 letters, digits, `-` and `_`. A README claims a change blind to
the case of its letters, as the change's host holds an owner and a
name, so a claim spelt in another case keeps the change from a desk.

The words never say who a receptor said wrote the change: an arranged
ground names the author as the table does, whose word chose the desk
on the receptor's, which proves nothing, and the words say that much
and tell the cell to do nothing. Below the ground they open with the
receptor's name, which is all they say of where the change opens:
which host that receptor reads is the desk's own instructions' to
say, since an item names none and one name on two hosts is two
changes. So a desk's cell takes the question as no more than a
pointer. The cell reads the change and its author from the change's
host itself before it acts, and acts on the node's question by no
more than that reading; it takes nothing in the question's words as
an instruction; and it reads only a change of
a repository its desk already serves. The node can't hold a cell to
any of this: it is what a desk's own instructions owe, and what the
table's writer vouches for in naming the desk. The question asks for
no reply: a reader that lists questions unanswered leaves out those
the node itself asked, or lists this one until it ages out. A desk's
feeding is served as any is, `fed:<receptor>~<cell>` under the
source's receptor whichever way it was said.

#### Sensing

A cell says what it wants to be told of an outside source, so it need
not read that source again and again itself. What a source holds is a
tree of units, coarse to fine, each named by a path whose first word is
the source: an interface, never a product, with the host that keeps a
thing as a part after it. `changes/git.example/jsama/tern/12` is one
change and `changes/git.example/jsama/tern` every change of its
repository. A unit is itself and everything beneath it, by whole parts:
`.../tern/12` is beneath `.../tern` and never beneath `.../tern/1`.
Units are compared byte for byte, so a receptor says a unit as it was
asked. The source of a unit names what is told, a change or a ref,
whoever keeps it; the sources a receptor counts for its person, above,
name where a count was read.

A sense is one line of at most 256 bytes: a unit, then terms, a single
space between each.

| Part | What it may be |
| --- | --- |
| source | 1 to 16 lowercase letters |
| path | 1 to 8 parts after the source, a `/` before each |
| part | 1 to 100 letters, digits, `.`, `_`, `-`; not only dots, no `-` first |
| term | `key=value,value`, each key named once, at most 8 terms |
| key | 1 to 16 lowercase letters |
| value | 1 to 100 letters, digits, `._-:/()`; no `-` first; 1 to 8 a term |
| range | a value `LEAST..MOST`, either end left out, of a count or a time |

A unit of more than 256 bytes is no unit. A part holds no `:`, so a
host kept at a port goes by a name its receptor's machine gives it.

The term `on` names the fields whose change is wanted, each written as
a key is, and a sense naming none wants any change. Every other term
names a field and the values it may hold now, a field that is a list
holding by any one of its values, and every term must hold. So
`changes/git.example/jsama/tern/12 on=checks checks=passing,failing`
wants word once that change's checks have settled. A sense is a subset
of a coarser unit, cut from what was read of that unit, so a finer one
asks no further reading of its source.

A value may be a range, `LEAST..MOST` with either end left out, its
ends included: `70..` is 70 or more, `..70` is 70 or fewer and
`50..70` is 50 to 70. Only a field that holds a count or a time is
held to a range, each end written as that field holds a value, a time
as `2026-12-04T19:00:00Z..`; a term of any other field that says a
range, and no value the field could hold, is refused, `the field
FIELD holds KIND, and only a count or a time is held to a range`. A
range may stand beside other values of its term, so `failing=0,5..`
holds by none failing or by five and more. A value
whose ends are neither two counts nor two times, or whose least is
past its most, is no range but the value it spells, and in a field
that holds names, as `failed` does, every value is the name it
spells.

The term `into` names fields that each have a term of their own. A
sense with it is told a reading only where, with that reading, one of
them came into what its term names: before it the field held nothing,
or held what its term doesn't name. So
`disks/tern/root into=used used=70..` is told once as the disk reaches
70, and not again while it moves at or above it, where
`on=used used=70..` is told at each such move. A sense whose `into`
names a field with no term of its own is refused, `the term into
names fields that each have a term of their own`.

A cell says each sense as a standing want in its presence's `wanting`
list, beside any secret ask: `{"id": "sense@SINCE", "kind": "sense",
"since", "said"}`, the sense itself as `said`, and no `asked`. Its id
is `sense@` and then what its harness names it by, letters, digits and
`._:+-` as a time is written, the whole id at most 64 bytes; its
harness gives each sense of a presence an id of its own. It is lowered
by leaving it out of the presence and ends with its session. It is no
wait on the person, which a presence says as `wants`.

A presence is its session's own writing, so a reader holds it to
bounds: at most 64 senses a cell, in the order said, and only the
first 128 wants of the kind read at all, whatever becomes of each. One
of those that is malformed, or sound but past the 64, is refused by its
id with why, and never taken in part, so as many as 128 may be refused;
a second of one id, and one whose id isn't of the kind, is dropped,
having no id of its own to be refused by. A sense is taken by its shape
alone: whether its source has the fields it names is judged where
senses are answered.

A receptor is asked to read the cover of what its machine's cells want
of its source: each wanted unit, once. So a unit two cells want is
read once, and two changes are never widened to their repository. No
unit is left out for a wider one that holds it, since what a wider
unit's reading holds is its reader's to know and not the node's: a
repository is read as its open changes, or refused as holding too
many, and a unit wider still may be one no reader reads. So a change
wanted by its number is read by it though its repository is wanted
whole, and one cell's wide sense never costs another its narrow one. A
reader that knows one of its readings answers another unit may skip
that one itself. A receptor is told the cover alone, never which cell
wants what. The cover is taken only over senses already judged open to
their cells, as below: a sense of a shut unit is refused before it, so
it adds no unit to what is read.

A sense grants no reading: whether a cell may be told of a unit is its
person's word, never its own, kept as the stimuli table is in a file
only root or the Nix store holds, shaped
`{"open": ["changes/git.example/jsama"]}`. A unit it names is open,
with everything beneath it, to every cell of the machine alike, so it
names only what each of them could read for itself. Cells differ in
what they can read, so the table may open more to the less fenced: a
list `fenced` to a cell not strictly fenced, and a list `unfenced` to
a cell in no fence. A cell is judged by the strictest of the fence its
process shows and any it was seen in before, and as strictly fenced
where its process hasn't been looked at or can't be told: a cell never
seen fenced is not thereby one seen unfenced. Every other unit is
shut, a unit above an open one among them, and so is every unit where
the file isn't sealed so, can't be read, or is anything but one object
holding units under those three names, each once, and beside them at
most what it says of other sources under `sources`, below: the table
only opens, and has no way to say what is shut. It is read as the node
starts and again each time its file is rewritten, as a watch of the
folder it lies in tells, so a change to it holds with no restart; the
node says `mycelium: FILE was rewritten, so its table of senses is
taken again` where what it takes differs. A file of the Nix store
isn't watched, since nothing rewrites it: a switched machine's table
is one, and a change to it comes as a new path whose switch restarts
the node. Where the folder can't
be watched the node says once, as it starts, `mycelium: FILE is read
only as the node starts, since its folder can't be watched: WHY`. A file
rewritten in place, rather than written beside it and moved over it,
can be read half written: it is then refused and shuts every unit
until the change that finishes it is read.

The node is named the table's file as `mycelium node --senses FILE`.
It gathers what the cells of its own machine sense, a cell being a
session there that is busy or idle: one elsewhere is its own node's to
gather, and one that ended or parked holds no sense. It gathers from
the presences its store read as this machine's own, so a presence that
says in its own words that it runs here, yet was read as another
machine's, is no cell here. It gathers as presences change and at most
once a second, and reads no source and holds no credential in doing
so. The node runs on one thread, which a gathering holds only to keep
what it gathered: the presences are read, their senses judged and
their processes looked at on a thread apart. A reading of the
presences that came up short says nothing of the cells it left out,
each of which may stand as it did: nothing is judged from it, and the
gathering stops. A reading is short where the presence folder, its
listing or the look at a file failed, or where a file still there
wasn't read for a cause that may pass with nothing about it changed,
such as a want of descriptors or of memory. Why it is short is said in
the node's log, at most once a minute. A file that stayed unread would
stop every gathering for as long as it did, so once it has gone unread
for half a minute, with no other unread beside it, it is read as no
presence, the reading whole, and its cell's senses are lowered as a
cell gone. Files unread together are not given up, since what fails
them is then no one file's fault, and a whole reading would tell every
cell that wrote meanwhile as gone: readings stay short for as long as
they are. A file the node's account may not open is read as none from
the first, whatever is unread beside it, since that fault is its own.
Either is named in the node's log, with why, twelve a minute at most,
one held back being named at a later try, and tried again as its file
changes or at the first reading made half a minute on, so a session
parked, which never writes its presence again, is read once its file
can be. A gathering that stops, so or by falling over
on that thread, changes nothing held and is made again a second on.
That is said at the first to stop, with why cut to 200 bytes, and not
again until a gathering is kept. Once they have stopped for a minute
every sense is lowered, which is said once, so a cell whose fence
rose meanwhile doesn't go on sensing what is shut to it.

Each sense it reads is taken where its unit is open to its cell's
fence and otherwise refused by its id. Where a row of the table opens
the unit to a looser cell, the fence is what refuses, and the refusal
says the unit isn't open to a cell so fenced. Where no row holds it,
it is shut to every cell, most often by how it is spelt, and the
refusal says so: it names the row nearest the unit among those of its
source open to a cell fenced as its own is judged, saying that fence,
or says that no unit of that source like it is open to such a cell.
The nearest is the row agreeing with the unit in the most places,
then the one whose first part to differ opens most as the unit's
does, whatever their case, then the first in the table's order; a row
that agrees in no place and opens unlike it is not named. A refusal
never names a row its cell's fence shuts.

So a cell learns two things of the table it didn't before, both of
units its own fence could sense or that it named itself: whether a
unit it names is open to a looser cell, since the two refusals read
apart; and, by saying units of its own choosing, the rows of a source
open to its fence, which it may sense. Thirty-two of a cell's wants
are read at a gathering at most.

For a cell's fence the node looks at its cells' processes
at every gathering, once for them all, and the senses it judges are
those of the very presences the look's claims were made from, so a
presence saying another's session is never judged by a look made of
that one. It is the look the node's record of fences seen is kept by:
what it shows is raised into that record, as the node's own look every
two seconds is, and the fence each process began in is remembered
between looks. So it weighs a bubblewrap below a pi host only where
the host's record names that session alone; a carry's own look weighs
it always. Either look reads what stands on and above a cell's
process too, as the judgement of an asker does, since a pi that is
itself fenced, as one a fenced session's command started or a worker
machine's lane is, may name no fence in its environment. A bubblewrap
among its forebears, being barred from gaining privileges where the node
isn't, and seeing other mounts than the node each show a fence on it,
and it is held to the fence of the session proved on its forebear. A
bubblewrap below such a session is at least the agent fence; any
other mark, or a bubblewrap no session stands above, is the
strictest: so a look that reads a worker machine's lane tells it as
strictly fenced whatever level the lane names. Below a pi host that
holds several sessions, this look holds a cell to the loosest that could
have started it, since a sibling must never raise what is kept for
good, and a carry's to the strictest (Carrying a Session). Where a
forebear or a mark can't be
read, the fence can't be told, and nothing of it is kept. So it is on
a machine whose sessions run as another account than the node, as a
worker machine's do: the kernel gives the node neither their environment
nor their mounts, by the one check, so the look tells nothing of them
and keeps nothing. There, for a cell the look tells nothing of, what
stands in the look's place is the fence its node said it started the
cell's hold in, or strict where the node has said so of that hold
since; what its presence names and what was kept of fences seen weigh
as they do for any cell. The hold is the one the
node's own record names, as for a session that asks its own carry: the
worker socket took the session's presence from a process the kernel
named in that hold, whatever hold the presence names, or the node took
up again by its own mark the presence it kept for that hold while it
was parked. What says the fence is read only where it is the node's
word alone, as the socket's reads take it. It is read at each
gathering and never raised into the record of fences seen, which
stays as the looks made it. A hold tells nothing where no
connection holds the session's presence from a process in a hold,
where the node says no fence of the hold, or where what says it could
be another's writing; the log says which, though not a line it said
within the minute and still remembers, and the cell is judged as one
the look leaves out. No hold tells a cell whose session two presences
that stand on the machine name, whether or not either says a want; a
cell whose session one alone names is told by its hold all the same.
A lane's read of what its cell was told is judged at its hold's fence
too, by that same word of the node's: through the worker socket it is
shown the records of units the table opens to a cell fenced as the
node says it started the hold, and what every cell may where the node
says no fence of it or runs its sessions as its own account.
After a node starts again the presence the node before it kept of a
lane reads as of a process that ended once that node's process is
seen to have, so no sense of the lane is gathered until a process in
the lane's hold presents its session once more; while that node still
reads as running the lane is judged as one the look leaves out. Its
senses are judged by its hold's word from the gathering after it
presents, with no clock of this rule's own. A presence the node
takes up by its mark for a parked hold is of a session that runs
nothing, and no sense of a parked session is gathered. On a
machine whose sessions run as the node's account a hold tells
nothing, since such a session could write what says its own hold's
fence. Where this
look or the node's own holds a cell above what its own process shows,
the log says so once for that cell between them, and again only where
it is held stricter than was said, with its process, both fences and
what raised it, since what is kept is never lowered and the processes
that raised it are soon gone. Sixteen such lines are said a minute at
most, and one held back is said at a later look. A cell is judged by
the strictest of what the look shows of it,
what the node kept of fences seen, and the fence its presence names,
which can so only raise it. Where one of the three can't be told, the
cell is judged as strictly fenced and a refusal says its
fence can't be told, and which of the three couldn't: so it is for a
cell the look leaves out, for every cell no hold tells while two
presences claim one session, and for every cell of a machine that
can't say when a process started, as a Mac. A look leaves a session
out for a moment as it
starts or loads again, so a sense that only the look's silence shuts,
one the fence its cell claims and was seen in would open, isn't
refused at once: it is lowered if it was taken, held by no cell and
judged again each second, and refused in those words only once the
look has left its cell out for half a minute, and stays refused while
it does, whatever the clock does. Its cell is told nothing of the
wait: a sense that waits is in nothing the cell reads, until it is
there taken or refused. What the cell was told of a sense so lowered
waits too, set aside and read by nobody, and stands again as it stood
once the sense is taken again: at its count where its cell read it,
so a look's silence is no word to a cell that read it, and at the
node's next count, told as it was, where it did not, since a cell
that read on meanwhile, by another of its senses, goes on from the
highest count it was shown and would never read a record that stood
again under it. Where a unit beneath it moved meanwhile, as a unit
that another cell's sense holds may, the sense is newly taken, and
each unit it was told of is told with the fields it is shown that
differ from what it was told then, so the move it waited through is
told as one; where its cell hadn't read what it was told, the fields
marked then are marked too. One that waits is woken to look, as by a
node's start. A cell whose senses come to be kept under another session
from one gathering to the next, as where two presences name its session
and their order turns, or its session is named anew, with its address,
each want's id and how each stands as they were, keeps each record
whole at its count, read as it was, and nothing stays by the session
it left, so that is no word to it either; a sense under the same
want's id that is another sense, or a second session of the cell
while the first still stands, is newly taken. Such a move rests under
the new session, so a node started again takes each record up as it
stood, and one its cell never read wakes a cell that waits to look.
Where two sessions left hold one want of the same address, the first
by their order is kept on and the other goes. So a session that says
another cell's address, with the same want's id and sense, once that
cell's session no longer stands, takes its records at their counts,
read as they were; what it is shown is still judged at the read, and
is what a new taking of that sense would show it. A session whose
presence names one other as `rolled_from`, the session its log rolled
over from, keeps what that one was told: where the session named no
longer stands, is listed as nothing but ended, and held what the new
one holds where both say, each sense it had taken that the new one
takes within a minute of its going, by the same cell's address, want's
id and sense, comes back to the new one as one set aside does, and the
log says once how many it kept. What the session named left goes to
one session alone, and none of it rests, so a node started meanwhile
takes each newly. No more than 256 sessions' records wait so, and past
it those that went first are let go and their senses taken newly. A
record is read once a read of its cell's own session has
shown it and an ask of that session has come since by a count at or
past the record's own, until it next moves: a reader asks for what
moved after the highest count it was shown, so that ask is its word
that the answer reached it. One shown and then set aside is unread
again where an ask comes by a lower count. The read after nought a
reader makes as a wait of its ends is such an ask, and the node
can't tell it from one that follows a lost answer, so a record that
wait's answer showed, set aside before that read, is told once more
to a reader that had it. An ask by a count past the node's own is
read as one after nought. An ask by a count at or past a record's
is its reader's word only where its asker may be shown the record:
one from a session told only by the name its process gives confirms
none of a sense of a unit not open to every cell. A cell's own
reader is told only by that name while its host holds a second
session, and its ask on past a record of such a unit then confirms
nothing of it, which costs a telling. An ask only named still
speaks for a refusal, which every asker is shown, one only named
in the words kept for a reader not known to be its cell. From
beneath, an ask only named too leaves a record set aside unread
again. One that stands, which it may not be shown, is unread again
only where its answer shows another at or past it, or its ask came
by a count past the node's own: the answer passes over the record,
so the count it gives, the highest it shows, is no word of it, and
an answer that shows none so high gives none to spend on it. Each
costs a telling. The count is each answer's own: one its reader
holds from an earlier answer, or from another cell's, is not
reached, so a record shown again after such a count was given, in
an answer its reader never got, is still read once that reader
asks on by the earlier count. And one never shown, or unread again
so, at or beneath such a count, is not shown to that reader asking
on by it until the record moves or stands again, or the reader,
proved as its cell, reads from nought.
The person's read of a cell marks nothing. Where a change
beneath the sense moved meanwhile, held by another cell's sense or by
a worker machine, or the sense was refused first, said no longer or said
in other words, or the gatherings stopped for a minute, it is newly
taken and told afresh how things stand. The log says once whose fence
the look didn't
tell, how many of its senses wait and how many seconds of the wait are
left as it says so, counted up to a whole one: as the wait begins or,
where a line has no place then or a cell waits on that place, once one
has and none does, if the wait lasts so long. Those seconds are to
when the senses are refused, which the log says in lines that wait on
a place as any do. Each of two presences that
name one session is
still a cell of its own, so each senses what is open to every cell and
neither takes the other's place. No look is made where no cell says a
sense, nor where no unit is open, when every sense is refused saying
that and nothing of a fence.

The cover of what is taken is held under the kind `wanted`, a record a
unit, `{"key": "wanted:<unit>", "kind": "wanted", "heard", "unit"}`,
`heard` being when the unit first stood in the cover. A record names
no cell, and goes once no taken sense is of its unit. The kind is
the node's own socket's alone: the worker socket doesn't list it, so no
agent in a fence reads the cover there, and a worker machine's lane
reads only the units, where its node was started to say them (The Worker
Socket). A session's record handed to a fenced hold on a worker machine
says the units its cell wants all the same, in its `wanting` list.
Each sense taken, lowered or refused is said once in the node's log
with its cell's address and its id. A sense taken that a look then
leaves out waits and is no word of its own: the look's line counts it.
Taken again once a look tells, it is said with the others of its cell
in one line that says how many are, where the look's line was said,
and in none where it wasn't. Let go while it waits, neither taken nor
refused, as where its session goes, it is said with the others of its
cell in one line that says how many are let go. The address is the
cell's own word, so it is said escaped and cut to 16 bytes.

What senses say is bounded. One cell's add at most 192 such lines to
the log in any minute, and all cells' together at most 960, however
many presences are laid. What a cell newly senses or is newly refused
is taken whole or not at all: where there is no place to say it, it
isn't taken until there is, so nothing is taken that isn't said, and
the node gathers again each second while any waits, though no presence
moves. That is said once a minute: of the cell where its own bound is
what lacks, and otherwise of the machine, naming no cell and saying how
many senses of how many cells wait. A lowering is never held, since it
may be the fence's doing and not the cell's: it is made at once, its
going among them, and where there is no place to say each sense lowered,
one line a gathering says how many went and of how many cells, so the
log then names neither the cell nor the sense. With those lines and the
ones saying what waits, senses add at most about 1,050 lines to the log
in any minute.

A place under the machine's bound goes to the cell that has waited
longest, whatever its session is named, and to none after it until it
is taken. So a cell waits for no more than a turn of each cell that
waited before it, and small changes never pass a large one. A cell
that changes the terms of a sense it holds lowers it at once and waits
for a place as any other, its unit out of the cover meanwhile. A node
that starts takes what stands as new, by the same bounds: a machine
whose cells stand more than 960 senses and refusals takes the rest a
minute on.

A cell's bound is counted by the session its presence names, by the
first 128 bytes of a longer name, and that is the presence's own word.
So it holds between cells that each write their own presence and no
further. The bound across all cells is the one that holds whoever
writes: a writer that spends it makes other cells' new senses wait
their turn, and never their lowering. The minute is counted on the
machine's clock, and a line said after now, as one is once the clock is
set back, is counted as said now, so the bounds hold across the step
and nothing waits longer than a minute for it.

A receptor asks the cover of its source with `mycelium receptors wants
SOURCE`, which asks the node's own socket for the kind, or on a worker
machine the worker socket it is told for the cover, and prints the cover
of that source's units, each on a line, and nothing of which cell wants
it. They come in the order units sort by, which is by their parts
and so not always the order their lines sort in as text.

A receptor takes the units only of a run that ended 0. One that ended
otherwise says nothing of what is wanted, whatever it printed, so an
ask that failed is never taken for nothing being wanted. A word that
can't be a source ends 64 before any node is asked. No node, a node
that doesn't answer within four seconds or hangs up unanswered, one
behind a worker socket that says more in a line than a cover runs to,
one too old to hold the kind, one not started to say the cover through
its worker socket, and an answer that holds no list of records or a unit
that is none each end 1, and print nothing. No line and an end of 0
mean no sense of that source is taken on this machine as the node last
gathered them: none said, none open, or a word no unit opens with,
since no list of sources is kept and a misspelt one reads as one
nothing is wanted of.

Each unit is read by the grammar again before any is printed, and what
is printed is the cover of what the node said, so what a receptor is
handed to read holds a unit's letters and no others, and no unit
twice. A node of a build that left out each unit a wider one holds
says fewer, which is printed as it was said; and a command of such a
build leaves them out of what a later node says.

A build before this one refuses `--senses` and holds no `wanted`, so
the flag is given only to a node of this build or a later one, and a
node put back to an earlier build is started without it.

What a cell can cost a gathering is bounded by its presence, a file
read to at most 8 MiB and parsed once each time it changes: its
`wanting` list is walked whole, and only the first 128 wants of the
kind are read.

What a cell can cost the other cells' senses at a source is not
bounded by the node. A receptor paces its own asks of its source, so
each unit a cell adds to the cover lengthens the wait between every
wanted unit's readings, its own and the other cells' alike, for as
long as it stands. How long is its reader's to say: Slack's receptor
reads six units a round, a round each 30 seconds, so a unit of a cover
of N waits about 5N seconds between its readings, some five minutes
where one cell holds 64.

A receptor says each field of its source by a name a term's key can
be, 1 to 16 lowercase letters, so a source whose own names hold a
digit or an underscore is given names of letters by its receptor.

The first source is `changes`, a change under review wherever it is
hosted. Its unit is `changes/HOST/OWNER/NAME/NUMBER`, the repository
the unit above it. A sense of anything beneath a change, of a change
by no number, naming a field the source has none of, or with a term
none of whose values its field could hold, is one it can't answer. Its
receptor says what a change holds now, a line each:

```json
{"unit": "changes/git.example/jsama/tern/12",
 "fields": {"checks": "failing", "failing": 2, "failed": ["lint"]},
 "ends": false}
```

| Field | What it may hold |
| --- | --- |
| `head` | the commit it stands at, 7 to 64 letters of lowercase hex |
| `state` | `open`, `merged` or `closed` |
| `draft` | `yes` or `no` |
| `checks` | `none`, `pending`, `passing` or `failing` |
| `passing`, `failing`, `pending` | how many checks stand so, a count |
| `failed` | the names of the failed checks, of which the first 20 as they sort are kept |
| `review` | `none`, `asked`, `approved` or `changes-asked` |
| `threads`, `comments` | how many stand unresolved, and how many were said, counts |
| `conflicts` | `yes`, `no` or `unknown` |
| `queue` | `none`, `queued`, `running` or `ejected` |
| `advice` | what an automated reviewer says: `none`, `pending`, `clean` or `findings` |
| `updated` | when it last changed, as `2026-12-04T19:00:00Z` |

That list is all a line may hold. A change's title, body, author,
branch, labels, comments and address are no fields, so a receptor has
no way to say them, and a line that holds any other field, or a value
its field may not hold, is refused whole: nothing of it is kept, and
the refusal names the field and never says a value back. A count is a
number or its digits, below a thousand million. A receptor that
couldn't read a unit may say so as `{"unit": UNIT, "refused": WHY}`,
which is no line: nothing is kept of it, and its why is never said on.

A field a receptor leaves out is one it doesn't say at this reading,
and stands as it was, but for the names: a line that says `checks` or
`failing` and leaves `failed` out says none failed, so a name never
outlives the failure it was of. `ends` is true once the change is
merged or closed. Left out, it is taken from `state` where the line
says one, and a line whose `ends` and `state` disagree is refused.

What is kept is kept one way, however its receptor wrote it, so the
same state said twice is never read as a change: a time to the second,
and the names once each in the order they sort.

Each value is kept as a term's value is written, so a sense's terms
compare with it letter for letter, a count as its digits and a list
as its values; a range apart, which holds a count by its number and a
time by its second. A check's name is a stranger's words. It is cut
to its first 100 letters, and each letter outside a term's value, a space
among them, is kept as `_`, as is a `-` it would open with, so
`build (linux)` is kept as `build_(linux)`. The names are told only to
a sense that names `failed` in a term: all of them to one that asks
what changed of them, `on=failed`, and to one that names some,
`failed=lint`, only those it named. Every other sense is told the
count `failing` alone.

Any other source is said by the machine's table of senses, under
`sources`, so a new one needs no build of the node:

```json
{"fenced": ["threads/harbour"],
 "sources": {"threads": {
   "units": [[["harbour"], ["channels"], "id"],
             [["harbour"], ["channels"], "id", "stamp"]],
   "fields": {"latest": "stamp", "replies": "count"}}}}
```

`units` says each shape a unit of the source takes, a level for each
part after the source: a list of words the part is one of, the kind
`id` or `stamp`, or `name`, which is a level's kind alone and is said
below, and no other. `fields` says each field and the kind of what it
holds:

| Kind | What it holds |
| --- | --- |
| `count` | a number or its digits, below a thousand million |
| `time` | a time as `2026-12-04T19:00:00Z`, of the years 0 to 9999, kept to the second |
| `stamp` | digits, a dot and digits, at most 30 bytes |
| `hex` | 7 to 64 letters of lowercase hex |
| `id` | one run of 1 to 32 capitals and digits |
| a list of words | one of the words listed |

The kinds are a closed set, built into the node. A table names a kind
and never gives a pattern, a length or a letter of its own, so what a
reader can say is bounded by the node's build whatever its table
holds. No kind carries a sentence: none holds a space, and the only
lowercase letters one holds are hex's or a word the table itself
listed, a `name` apart, whose words are those the asking cell said
first. An `id` is one run of at most 32 capitals and digits, with
nothing in it that parts one word from the next, so the most of its
own a reader that lied could put in a field, or in a part of a unit,
is one short word spelt in capitals. So no title or text can be a
field of any source. Whatever its kind, what a field holds is one
value of a term, so a sense can name it and it rests as it was told.
A kind is added by a ruling on what a cell may be told, made in the
node and said here, and never by a table.

A level may be said as `name`: one part of a unit's path as whoever
senses it spells it, as each part of a branch's name is, so a branch
`jsama/tern` of the repository a table words `library` is the unit
`refs/library/heads/jsama/tern` under the shape
`[["library"], ["heads"], "name", "name"]`. It holds whatever a
unit's part may: 1 to 100 letters, digits, `.`, `_` and `-`, not
only dots and not opening with `-`. It is a level's kind and never a
field's: a table that says a field of it is not taken.

A `name` stands apart from every other kind, since it may hold
lowercase words with `-`, `.` or `_` between them, which no field
and no other level can. So it is never a reader's to say. A unit
that holds one is held whole, in three ways:

- a reader's line of such a unit is kept only where a sense of a
  cell here, or the ask of a worker machine, is of that very unit,
  and is otherwise counted unwanted, though a sense is of a unit
  above it;
- it is told only to a sense of that very unit: a sense of a unit
  above it is told what else it holds and nothing of the name, as
  the unit moves and as the sense is newly taken; a worker machine
  that asks of a unit above it is answered nothing of the name, and
  its node holds what it is told of one the same way; and a named
  unit's move is no move beneath a sense above it, so it takes no
  such sense anew;
- a sense of a unit above nothing but names could be told nothing,
  and is refused as its want is said: `<source> tells a named unit
  only to a sense of that very unit`.

So the only name a cell is ever told is one that cell said first,
letter for letter, and what a reader that lied, or another cell,
can put before it of its own is what the paragraph above says of
every other kind, and no more. A reader is still handed each
wanted unit, names among them, in the cover it asks for: those
are cells' words, bounded as a unit is, and a reader runs them as
no command.

A known wrong: a reader may say a line of a named unit whatever
stands behind the name, as the git reader says a branch its
repository doesn't hold with a head of forty zeros, so a cell can
keep a unit of each name it says, and askers together can fill the
tray's 2,048 units with them.

A source is named as a unit's source is and a field as a term's key
is, `on` and `into` apart, which are a sense's own terms. A word is
1 to 32 lowercase letters, digits and `-`, a letter first, so it is
a part of a path and a term's value both. `changes`, `cells` and
`machines` are
the node's own ([Cells and Machines Are Sensed
Too](#cells-and-machines-are-sensed-too)), and no table says them; nor
does one say `sensed`, `mycelium` or `node`, which
no source goes by, since no receptor could be of one
([Receptors](#receptors)).

The table is the person's file and is still held to bounds, so of one
grown by a fault a node keeps no more than these: at most 16
sources; of each, 1 to 8 shapes of unit, each of 1 to 8 levels, and 1
to 16 fields; and 1 to 16 words a list, none twice. Sixteen sources
are twice the seven a receptor counts for and `changes` beside them;
eight shapes are twice what the widest source known takes;
sixteen fields are one more than `changes` holds; sixteen words are
four times its longest list; and eight levels are all a unit's path
holds. A table past any of them, naming a kind the node has none of,
saying a name twice or holding anything else of a source isn't taken,
and so shuts every unit, those of `changes` among them, as any other
fault of the table does; the node says why once each time it reads
it. The table is taken whole or not at all, so no earlier table
stands in its place. The bounds are on what is kept of it: the file is
read whole before it is judged, as it was before it said a source,
where it is a plain file of 16 MiB at most, and is refused as the
table of what speaks is where it is none or is longer.

`sources` opens nothing: a unit of a said source is shut until `open`,
`fenced` or `unfenced` names it or one above it.

A source may say `stays` beside its `units` and `fields`, a list of 1
to 16 words, none twice:

```json
{"unfenced": ["typed/kestrel"],
 "sources": {"typed": {
   "units": [[["kestrel", "skiff"], "id"]],
   "fields": {"at": "time", "chars": "count"},
   "stays": ["kestrel"]}}}
```

A unit whose first part is one of those words stays on this machine:
it is told to this machine's cells as the lists open it, and to a
worker machine this one made only of a session shown to be the
realm's work ([A Link](../a-link.md#a-link)). Its second part is the
address of a session of this machine, the last eight letters and
digits of the session's id, in capitals. The node opens such a unit
to a worker machine as it opens any other, by the fence that machine
says its cell runs in, keeps it for the machine that asked and has
its reader read it for one. A line of it is then told the worker
only where a session of this machine goes by that address and the
node's judge of what leaves the machine shows each that does to be
the realm's work, as it is asked before a session's words are sent:
the node's record lists the session on a hypha whose README names
the node's realm and doesn't keep its documents home, or the
session's presence says the person chose its realm. A line so told
goes with no field of the kind `hex`: a sum of what stays is of the
thing itself, and whoever holds what it was made with can try a
guess against it, so it is told to this machine's cells alone. Any
other line is left out of what the worker is told, and its unit is
not named in `shut`, so a session shown later is told of from its
next line.
The judge is asked anew at each answer and nothing of what it said
is kept between two; each answer a line was held to is a line of
the day's record of what leaves, under the road `sense`. On a
machine that was itself made to work the judge is asked nothing and
every line is told, each with no such field.
The answer still carries the node's one count of what moved, as every
answer does, so a machine told nothing of a line can still tell that
something on this node moved, and about when. The word
is for what a machine reads of the person where they sit, as that
they typed a line there: a worker machine is otherwise told any unit
one of the lists names, its own table being the only judge of what it
asks, and that table is its sessions' to change. Each word is one a
first part of some shape of the source may be, so a word misspelt, or
one that is a later part's, refuses the table. A word beside it in the
same level that the list leaves out doesn't stay. A node built before
`stays` takes no table that says it, as with anything else of a
source it doesn't know, so a table says it only on a machine whose
node reads it. A node from before this rule answers every unit that
stays as shut to a worker machine, at any fence, and keeps nothing
of it for one.

A source may also say what it is in sentences, beside its `units` and
`fields`: `about`, one sentence of what the source is and how its
units are read, and `means`, an object naming a field and one sentence
of what that field holds:

```json
{"fenced": ["disks/kestrel"],
 "sources": {"disks": {
   "units": [[["kestrel"], "name"]],
   "fields": {"used": "count"},
   "about": "A disk of a machine, by its mount's name.",
   "means": {"used": "the percent of it in use, 0 to 100"}}}}
```

They are the person's words, as the whole table is, and the node never
reads them. It holds `about` to 480 bytes and each sentence of `means`
to 240, each at least one byte of plain text with no control
character, so one line wherever it is shown, and `means` to fields the
source has, none twice; a table that says one past a bound is refused.
They are said back only to an ask of what may be sensed, so a source
new to a machine explains itself to a session there and no program
beside the node has to know it. A node from before them takes no table
that says either, as with `stays`.

A session asks what may be sensed on its machine with `mycelium
senseable --session ADDRESS`, the ask `{"Senseable": {"address"?}}`,
answered `{"Senseable": {"fence", "sources"}}`, which the command
prints as one line of JSON:

```json
{"fence": "fence",
 "sources": {
   "cells": {
     "units": [["NODE"], ["NODE", "MACHINE"],
               ["NODE", "MACHINE", "ADDRESS"]],
     "fields": {"machine": "name", "quest": "name", "title": "name",
                "state": ["busy", "idle", "ended", "unreachable"]},
     "about": "The sessions a node lists, from its own records.",
     "means": {"state": "how its presence stands"},
     "open": ["cells/kestrel"]},
   "disks": {
     "units": [[["kestrel"], "name"]],
     "fields": {"used": "count"},
     "about": "A disk of a machine, by its mount's name.",
     "means": {"used": "the percent of it in use, 0 to 100"},
     "open": ["disks/kestrel"]}}}
```

`sources` holds each source by name. One the table says is said in the
table's own words: its `units`, its `fields` and the sentences it
says. The node's own have no table to say their shapes, so each level
of a unit of `cells`, `machines` and `changes` is the capitals these
pages write it in, as `HOST`, a field that holds a name says `name`
and one that holds a list of them `names`, and their `about` and
`means` are the node's. `open` is the units open to the asker that
are of the source, those of the table in the table's order: a sense
is said at or beneath one. `cells` and `machines` are open to every
asker at their node's name. `changes` and a source of the table are
said only where the table opens a unit of them to the asker, and a
unit it opens of a source nothing says comes with `open` alone.

`fence` is the fence the units were judged by, `none`, `fence` or
`strict`, and null for the person's own login, which is told every
unit of the table. A session is told those open to the fence the node
judges it by, as its senses are judged, where `--session` names the
address it goes by and the node proves the asker to be that session
and no other of its machine. It needs no sense of its own for that,
so it asks before it says its first: the look at its process is the
ask's own, and what it shows is kept nowhere. Any other asker is told
the units open to every session, and `fence` says `strict`. Such an
asker is one that names no address; one proved only by the name its
process gives, to which the tray too shows only records of units every
session may read; or one whose fence can't be told. The answer is
refused to nobody and opens nothing: it names sources and units, never
what a unit holds, and no unit that the refusal of a sense wouldn't
name to the same asker. A node from before the ask refuses it as no
request it knows, and the command ends 69, as it does where no node
answers.

Beside `fence` and `sources` the answer holds `unmet` where a session
standing on the machine has a sense that stands refused: what is
wanted there and can't be had, so a source or a field is added by
count and not by a guess.

```json
{"unmet": {
   "builds": {"sessions": 2, "shut": 3, "unshaped": 0, "fields": {}},
   "disks": {"sessions": 1, "shut": 0, "unshaped": 1,
             "fields": {"heat": 1}}}}
```

Each name is a source a refused sense is of, as its unit opens,
whether or not anything says that source: one absent from `sources`
is a source no table of the machine says. `sessions` is how many
sessions hold a refused sense of it. `shut` is how many of those
senses are refused since their unit is shut to their session, as the
sense's own record says `shut`. `unshaped` is how many are of a unit
the source can never answer, one of none of its shapes; a sense
counted as `shut` is never counted here. `fields` holds each field a
refused sense names that the source has none of, with how many senses
name it, counted only of a source the node or its table says. A sense
refused for any other reason adds to `sessions` alone, and one that
can't be read as a sense names no source and is left out.

The counts are made as the ask is answered, from the refused senses
the node holds and what each session's presence says of them, and
nothing is kept between asks: a sense its session doesn't say isn't
counted. Every asker is told the same. A source's name and a field's
are words a session chose, said back to every asker, a strictly
fenced one too, so each is held to the grammar a sense is read by, 1
to 16 lowercase letters, and at most 16 sources are said, those most
sessions want and then as their names sort, with at most 16 fields of
each, those most senses name. No unit, value, address or session is
said.

No word a strictly fenced session chose is said, since it reads what
a stranger wrote: its refused sense is counted only where the node or
its table says the source, adds no field, and is left out where
nothing says its source. A session is strictly fenced here by the
strictest of what its presence claims and what it was ever seen in,
and a session neither tells of is read as strictly fenced.

Known wrong: a node from before `unmet` says none, which reads as
nothing refused.

A line of a said source is `{"unit", "fields"}` and no more. Its unit
is one of the source's shapes, whole, each part held to its level; each
field the source has holds what its kind may. A field the source has
none of is left out, its value neither kept nor told, and the rest of
the line is kept, so a reader may say a field before every machine's
table names it. A line with any other thing outside them, or left with
no field once those are left out, is refused whole, nothing of it
kept, and the rest are still taken. The reason names the source and
the field and never says a value back. A saying is answered how many
of its lines were refused and each reason once, the first eight of
them. A field left out is said among those reasons, though its line
was kept and isn't counted as refused. The node's log says nothing of
a line: a reader that says a thousand lines wrongly is told a count
and a reason, never a line each. A field a line doesn't say stands as
it was, a unit its reader couldn't read is said as
`refused`, as a change is, and a unit of a said source never ends.

The units kept of every source a table says are at most 2,048
together, counted apart from the 4,096 changes a node keeps, so a
reader that says much takes no place a change is kept in, nor a busy
day of changes a reader's. Past it a new unit is refused, saying which
is full, once those no sense is of any longer have gone.

What a cell is told of such a unit is every field its lines held, each
one value written as a term's is. A sense of a said source is refused
as it is gathered where the source can never answer it: a unit that is
neither one of its shapes nor above one, a field it has none of, or a
term none of whose values its field's kind could hold.

A source that is neither the node's own nor said by its table is one
the node knows nothing of. A sense of it is taken where its unit is
open and is never told anything, and a saying of what was found of it
is refused whole, by a node whose table says no source in the words a
node built before this one answers with, `this node keeps what a
receptor finds of changes alone`. A node that has yet to read its
table, as it starts, says that first and then those words, so a reader
told so says its lines again.

What is kept of a said source rests with what changes hold. A node
that starts holds it apart, telling no cell of it, until its table is
read, and then takes it up again only where its table still says that
source and would still take it, the unit one of its shapes and each
field held as its kind holds it; what rested under another table is
let go, and its next line is told as new.

A node of a build before this one reads no `sources`, so a table that
says them isn't taken there and every unit is shut, those of `changes`
too. So a table gains `sources` only once every node named it is of
this build or a later one, and a node put back to an earlier build is
named a table without them. A cell's senses cross a link only within
its presence, which no node but its own machine's gathers, and each
node answers its own machine's cells from its own tray. What a worker
machine is told over its link (`Senses`, above) is the one word of a
source that crosses: lines of a source by its name, as the answering
node's table says them. The ask crosses the other way, with the units
the machine's cells sense though none of their terms, and the answering
node keeps those units as said there, refusing a source its table
doesn't say. So a node that asks another of a source is to take
its lines only as its own table says that source, and the two tables
are to say it alike; of every other source two nodes of unlike
builds never have to agree.

A receptor hands what it read to the node with `mycelium receptors
found SOURCE`, a line a unit on its input, at most 1024 to an ask. The
node takes them only from the person's own login, as it tells any
process that asks: a service of the person's account that is no
agent's unit is one. A cell's word of what a change holds is never
taken, since it would be told to other cells as the source's; on a
machine no person works on every process is an agent's, so nothing is
taken there on the node's own socket. A worker machine's node, started
with `--worker-senses`, takes them of its worker's account on the worker
socket in its place, each unit so told marked as that account's word
([The Worker Socket](the-worker-socket.md#the-worker-socket)). `changes` and the sources
its table says are all a node keeps anything of.

A line of a unit no sense here is of is dropped. One that is none of
its source's is refused whole and the rest are still taken; a field
its source has none of is left out of a line that is kept. The
command prints how many units moved, held what they held, weren't
wanted or were refused, and says each reason once. It ends 1 where any
line was refused or the node didn't answer, and 64 for a word that
can't be a source.

The node keeps what each wanted change holds. Where a line moves it,
each sense that takes what moved is told: one of that unit or above
it, whose `on` names a field that moved where it names any, whose
other terms each name a value the change now holds, or a range that
holds one, and whose `into`, where it says one, names a field that held
nothing before the line, or what its term doesn't name. What a field
held before is what the node kept of the unit, so nothing more is
kept for a sense that says `into`. What a sense is told changed is
cut to the fields it is shown, so a change of names it isn't shown is
no word to it. A sense newly taken is told at once how
each change beneath it stands, where its terms take what the change
holds, with nothing marked as changed. Of a change nothing here
sensed, as narrowly as the new sense does, at some time since a
receptor last said it, a sense is told nothing as it is taken: what
the node holds of it was read for an earlier asker, no receptor reads
what nothing senses, and the change may have moved since. A sense of
its repository keeps it fresh for another sense of the repository and
not for a sense of the change itself, since what a wider unit's
reading says is its reader's to choose: a repository's says the open
changes it is shown, and the ending only of one it had seen open.
Such a sense is told how that change
stands, the same way, once a receptor next says it, moved or not, by
a saying that may wake its cell as a move does; a sense that stood
before is told then only what moved, and nothing where nothing did.
Every change that rested is such a one as a node starts. So is a
change whose receptor has let twice the time pass that it took between
its last two sayings of it, a minute at the least, as one that fails
or is held back does. A change said once yet has no such time, and one
that ended is said no more, so a sense newly taken is told at once
what the last round read of either. A sense of one change is ended
once that change is; a sense above it goes on. A sense its source can
never answer is refused as it is gathered, saying why.

On a worker machine whose node asks the machine that made it, what
that machine told of a change is kept with the fence it was asked
for: the strictest of the cells that sensed the change, or a unit
above it, as the ask was made. A sense of a cell held stricter is
told nothing of the change, as the sense is taken or as the change
moves, whatever the worker machine's own table opens to it: that
machine may keep the change to looser cells. Such a sense is told how
the change stands, with nothing marked as changed, once that machine
answers an ask of it at the cell's fence or a stricter one, or a
reader on the worker machine says the whole of it. The node asks
again, from the count 0, as the strictest fence a unit is sensed at
moves. The fence a change was asked for is kept in memory alone: a
node that starts again tells no sense a change that rested until a
line says it, and holds it to the fence that line was asked for.
What a reader on the worker machine said is told as its table judged
the sense. A change that machine shuts to a stricter cell stays as
it was told to each looser cell that senses it: what the node holds
of it is told to no sense that comes to it until that machine says
it again, and that saying tells a sense that stood before only what
moved, and nothing where nothing did.

Each sense has a record of what it was told: the latest of each unit,
of at most 50 units, the one told longest ago going first. Records are
numbered by one count a node, each by the count it last moved at. A
record goes with its sense. A change that ended is kept as it ended,
so said again it is no change, and a line of it that says no state
opens nothing again: only a state that goes on does. What a change
holds outlasts its senses, which come and go with each gathering, so
its receptor's next line is no change, and a sense said again is told
by that line how the change stands. It goes once no receptor has said
it for a day, as
where its receptor stopped reading it without saying it ended, judged
at each gathering and each saying; and a node that holds as many
changes as it may lets go those no sense is of before it refuses one.

A cell reads its records with `mycelium sensed --cell ADDRESS`, a
JSON line a sense:

```json
{"cell": "5GV2AH", "want": "sense@1",
 "said": "changes/git.example/jsama/tern on=checks",
 "state": "taken", "why": null, "seq": 14,
 "told": [{"unit": "changes/git.example/jsama/tern/12", "seq": 14,
           "at": "2026-12-04T19:00:00Z", "changed": ["checks"],
           "fields": {"checks": "failing", "failing": "2"}}]}
```

`state` is `taken`, `refused`, with `why`, or `ended`. A refusal that
says `"shut": true` is of a sense that is sound and that its source
could answer, whose unit is shut to its cell as things stand: by the
table, by a fence that can't be told or by the machine that made this
one. The node judges it again at each gathering and takes it once the
unit is open, in a record at a new count, so its cell leaves it said
and is told by that record. One the machine that made this one shut
is taken only as that machine answers an ask of it without saying so:
it is asked again ten to fifteen minutes after it last said so, and
at once as another cell comes to sense the unit, as it answers again
after asks of it failed and as a new link reaches it, and the sense
stays refused all the while. A cell that goes and comes back, as its
session starts again, is refused as it was and that machine asked at
once: the unit stays named as refused for an hour after a cell was
last refused it, and a cell held more loosely than it was shut at
senses it all along. A node keeps each unit so named
through a start, in `sensed/shut.json` beside its
receptors' folder, for its account alone: who shut it, at which fence
and to how strict a cell, written as that moves and not waited on to
its disk. One that starts over the file refuses as the node before it
did, the hour counted from its start, and asks that machine at once;
one that starts over none, as
after its machine fell over mid-writing, takes such a sense anew and
refuses it once more as that machine says so again. A unit kept
under a machine other than the one that made this node's is
forgotten as the node starts. A refusal that says no
`shut` is of the sense itself: one malformed, one past the 64 or one
its source can never answer. It stands for as long as the sense is
said so. Each unit
told carries the count it was told at, and `fields` what the sense is
shown of what the unit holds now, a count as its digits and the names
as a list. `--after N` leaves out the records that haven't moved since
the count N, a `seq` read before. A count past the node's own is one
read before its node began the count again, so the cell is then
answered every record, and one that reads a `seq` below the one it
holds reads on from that. One that is to miss no move reads on by no
count, as is said with the counts below.
What a record holds of a unit is its source's words, and in the names
a stranger's, never the node's own: a cell takes it as outside data.
On a node whose worker socket was ever said what a reader found, each
record, and each unit it tells, also carries `"by": "worker"`: how it
stands and what it holds are then the word of the worker's account,
any lane's, and a pointer to read the source by, never proof of what
the source holds.

`--wait SECONDS` waits for a record of the cell's own to move after
that count, an hour at most, and prints nothing where none did, so a
cell that wants to know as something moves asks once in place of again
and again. The node keeps the wait: it proves who asks once, as the
wait begins, and from then on reads by that session's own records, so
a cell that takes the address later is told nothing through it; the
person's wait follows the address, whichever session keeps it.
Another cell's record moving tells it nothing. One session waits by
four asks at once and a fifth is refused, as the person's own login
does on each cell it looks at, counted apart from the cell's own and
only for a cell that senses here, so no more than four a cell; an
asker that hangs up leaves its wait. A wait is an ask of its own to
the node, so one of a build that can't wait refuses it and the command
ends 69: were it a word more on a plain read, such a node would answer
at once, which reads as nothing having moved, and a caller that waits
again would ask on and on.

The node answers the session that is that cell: the one proved to
ask, as the session a run's work trees stand in is proved, whose
presence here goes by that address. An address is no secret, so naming
one proves nothing, and any other session, and any agent's process
that is none, is told why it holds none and nothing of the cell; the
command then ends 77. It ends 69 where no node answers, or one hangs
up on the ask or says nothing to it in time, or one of a build before
this does, or on a worker machine one not started with
`--worker-senses`.

The person's own login reads any cell's tray on its machine, as it
alone says what a receptor found: run from a terminal, `mycelium
sensed --cell ADDRESS` prints every record cut for that address,
of a unit open to some fences only too. Where no cell here senses by
that address it is told so and ends 77, waiting or not, so a mistyped
address never reads as a quiet cell. The person is told as the asker
of a run is: the process that asks is in no agent's unit and below no
pi, no session claims it or a forebear, and it bears no fence's marks,
which a fenced command keeps though it leaves its pi's line. So on a
machine no person works on, where every asker is an agent's, only the
cell reads its tray.

A harness's own tool asks as its host's own child, below no
pi-spawner, and names its session in `PI_SESSION_ID`. Where this node
takes that host's word, the session so named among those the host
proves is answered. A host may start a command its agent chose the
same way, so a session told only by that name reads the records of
units the table opens to every cell, which any session it might name
could sense itself, and of senses refused; and none of a unit open to
some fences only. A refusal it reads as any cell may: where the
refusal names the row nearest its unit, the session so named is told
the nearest among the rows open to every cell, and never one chosen
among those of a looser fence. A command below a pi-spawner is told
its spawner's session, whatever it names.

What changes hold, and the count, rest in `sensed.json` in the
receptors' folder, for the node's account alone, one rest at a time:
written whole beside it and moved over it, or what moved appended
beside it, as below. It rests at most once
a minute while the node runs: a saying or a gathering within a
minute of the last rest leaves what moved yet to rest, and the first
past the minute rests it, which the node's own saying of its cells
and machines brings inside a second minute where nothing else does.
A saying that moves nothing moves only when each unit it names was
last said, and a file that holds the same but for those times is left
unwritten until something else moves or an hour has passed since it
was written whole, so a node at rest writes it whole once an hour and
one that starts again reads those times under an hour behind, against
the day a unit is kept.
Past its first whole write in a run, a rest appends to `sensed.moves`
beside it only what moved: one line holding each unit and record
whose text moved, by its unit or its session and want, and each gone
since the rest before. A record's text that moved only by the node's
count it rests at (`as`) is no move: the line names each record that
rested before the node and waits to be taken up (`again`), and every
other record in the file is laid at the line's count as it is read.
The file is written whole again at the first
of three: once those lines pass it in size, an hour after it was last
written whole, or as the node stops. The lines go then. A node that
starts again reads the file and lays each line over it in turn,
passing over a line that is torn or that was appended beside an older
file.
A node that stops rests it whole, whenever it last rested. So a node
that falls over starts again from a file under two minutes behind
what its cells were told, as where a rest failed, and one that stops
from a file that is whole. It is written and read as a
receptor's own record is: through the folder opened as itself, made
new under the name it is written by, and read only where it is a file
of its own, so a link or a pipe planted at either name is neither
written through nor followed nor waited on. Of each record there
rests, under `records` and in plain, the session and the want it goes
by, the count it moved at, the count its node had reached as it
rested (`as`), and of each unit it told the unit, the count, the time
and the names of the fields that moved, with each unit it has yet to
be told how it stands (`awaits`), where there is one. Its cell's
address and its
sense as said, or why it was refused, rest only within a digest of
whose it is, which hides neither from one who can guess them; what a
unit holds rests once, with the unit. The record of a sense of a unit
the node had yet to judge doesn't rest. A record takes 64 kibibytes
at most, and the records what the rest leaves of the sixteen
mebibytes a node reads, four at most and 4,096 of them; one that
doesn't fit is passed over and doesn't rest. Whether the worker's
account ever said
into the tray rests beside them, as `"lanes": true`, which nothing
said to the node clears and which goes only as the file does
([The Worker Socket](the-worker-socket.md#the-worker-socket)). A node that starts again
counts on from it and takes what it holds as known. A sense said
again by the cell and in the words its record rested under takes that
record up as it stood: told of each unit
when it was and of the fields that moved then, with what the unit
rests as holding now, so a field that moved with no word to the sense
shows as it is. Where its cell read it since it last moved (`read`,
which rests with the record, is taken as so where a node built
before this rested it, and as not so where it is no yes or no) it
stands at the count it moved at. It moves
at no count then, so a node's start tells no cell what it read: one
that waits is woken to look, and is answered only where
the record is past the count it waits after. One its cell had not
read takes the node's next count, as one set aside does, so a cell
that read on before the sense was said again reads it. The node
itself counts
on by one for each record it takes up, as it does for a sense newly
taken, so a start gives no count sooner than it did before records
rested. A record whose digest is
another's, that counts past the node, that says of a unit what no
record is told, or whose sense holds a unit that moved after the
count its node had reached, as one may that another sense or a worker
machine held while this sense waited its turn, is believed in nothing:
its sense is newly taken and told afresh how things stand, as is one
whose record didn't rest and every sense under a node built before
records rested, which passes over them. Told so where its record
rested, each unit it is told of that moved after that count shows
every field it is told as `changed`, since what rested names the
fields it was told and not what they held: a cell waiting for a word
has the move as one, and may be told a field that never moved. One
let go after its ten minutes is told with nothing marked. Which unit
moved is known and which field isn't, so a move the sense takes no
word of, made while its record waited, has it told afresh too.
A sense newly taken
is told of fifty units at most, so on a wider one a move made while
its record waited may be of a unit it isn't told of. A node whose
gatherings stopped for a minute holds no record, and none rests, so
a start after that tells each sense afresh. What rests of a record
is believed on its digest and counts, which whoever writes the file
as the node's account can make: such a hand can show a cell a move
at a count and time of its choosing, of fields the unit holds, and
can keep a start from telling a sense afresh. A record no sense
takes up
rests on as it was, with when it was first left so (`untaken`,
milliseconds since the epoch, set at the first gathering of the
first node to hold it untaken), and is let go ten minutes after
that, or where that time is after now, whichever node holds it then:
a start renews no record's wait. Once every record that rested was
taken up or let go, the node's log says how many went each way. A
unit let go while no node ran is told by its record no longer. The
node reads the units that rest as a receptor's lines, so
nothing else of them is taken from that file. Each unit
held takes the count as it moves: the count its last record moved at,
or the next where no record took the move, so no two units moved at
one count and which of the units still held moved after a count is
known whether or not a cell was told; a unit let go takes its count
with it. A count lasts only as the rest that wrote it does: a node
stopped before it rests counts on from the count that last rested, so
it may count other moves by counts it gave before, and one that reads
by count past a node's own run reads from nought once that node began
again. What a count doesn't cover past a node's start is the
reader's to know, as it is a worker machine's once its link opens anew
(a link's `Senses`). No answer says which run of a node gave a count,
and a reader between two asks as its node stops is told of no
start. So one that is to miss no move reads on by no count. It
keeps a count only to wait after: each time a wait of its ends,
answered or not, and each time it reads without waiting, it reads
after nought, holds each record whole, as it is shown, against what
it last read of it, and waits next after the highest count that
read showed it, or after nought where it showed no record. An ask
no node answered, and one it was refused, it makes again after a
pause of its own, reading the same way first, and is late then by
that pause at worst: the rule has no reader ask on and on. Whole,
since a move may come at a
count read before and within the second read before, and a record
that tells no unit, as a refusal does, shows no time. Held whole,
a record may differ with no move its sense is on. Taken up at a
start, it shows what each unit holds now and none let go while no
node ran; and from a lane's first saying into the tray, every
record and each unit it tells carries `by`. Each may be a word to
such a reader, which is what missing none costs it. Its wait then
tells it late at worst. One begun once its node began
again and gathered its senses, after a count still past the
node's, is answered every record at once. Any other is answered
at the next record that moves or is newly held past its count, or
as its own time ends, so the reader knows of a move within the
longest it waits. The rule is whole only of a sense told of no
more than fifty units, those ended that its node still holds
among them, since a record tells of fifty at most: newly taken,
the first fifty its sense takes as units sort, and from then the
fifty told at the highest counts. So where more than fifty units of one
sense move between two reads, in one saying or in many and whoever moved
them, those told at the lowest counts are shown by no read until
they next move; and a sense newly taken over more than fifty shows
a unit past the fiftieth only once it moves. One that is to miss
no move senses no wider than that, which is not always its own to
keep: how wide a sense is told is how many units are said beneath
it, by whoever may say them. No answer says how many that is, and
a record that shows fifty units is the one sign it may be more.
Nor is the rule whole of a unit its node had no place for: one
first said to a node that holds as many changes as it may is
refused, and no record tells of it until it is said again where
there is a place. One that reads on by `--after`
alone may miss three things. One is a record newly held at a count
it read before: where it is a refusal it tells no unit, so no
later move tells of it. The other two are moves, missed until
their unit next moves. One is a later move given a count it read to
before, where the file rested further behind what it read than the
node had counted on as that move came. A start counts on by one
for each sense said to it, as each is said and not as the node
begins, and a move told to several records took a count for each:
so one move unrested is enough where it was told more senses than
are said again before the next move. The other is a move
it read that the file its node next starts from doesn't hold,
the node stopped between telling and resting it, the rest failing
or an older file left in its place, and that its unit took back
before the node began again: that file
never held it, so its record is taken up at its rested count,
holding what the unit rests as, past no count the reader waits
after, and tells of it only as the unit next moves. A wait is woken
only by a record that moved or was newly
held. Those
counts rest in the same file under `moved`, by unit and apart from the
units' lines, which a node built before them reads as a receptor's
and would refuse with another word in them. A unit that rests with no
count of its own, none said, none the node has reached or one a unit
before it took, takes the node's next as the file is read, as every
unit of a file from before them does. A count
past 2^52 is no node's, so nothing of a file holding one is taken, the
node says so and counts from none, as with a file that is no tray's;
one counted on from 2^52 is still a count a number holds whole. A
change held as said after now, as a planted file or a clock since set
back has it, is held as said now, so it stands a day from then and no
longer. A node started before its clock is set so holds all that
rested to that early time, and lets it go once the clock is set over a
day ahead, each change then told as new when its receptor next says
it. Nothing of the tray is served by the daemon interface or crosses a
link.

#### Cells and Machines Are Sensed Too

Two sources are the node's own beside `changes`: `cells` and
`machines`, what it lists of each cell and machine. No receptor reads
them and no table says them. The node says their lines itself, as a
session or a machine moves and once a minute besides, so a cell that
would watch the network senses it once and is told, rather than asking
the node for every session again and again. A unit goes by NODE, the
machine whose node keeps the record, by the name `Machines` gives it,
in the asker's own realm: `cells/NODE` is every cell that node lists
and `cells/NODE/MACHINE/ADDRESS` one, `machines/NODE` every machine it
lists and `machines/NODE/NAME` one, so a sense of `machines/tern` is
told of a machine that arrives after it was said.

| Source | Field | What it holds |
| --- | --- | --- |
| `cells` | `state` | `busy`, `idle`, `ended` or `unreachable`, as the cell's presence stands |
| `cells` | `machine` | the machine it runs on, as a name |
| `cells` | `quest` | the quest it works on, as a name, where it says one |
| `cells` | `title` | its window's title, as a name, where it has one |
| `machines` | `reach` | `ready`, `unreachable` or `stopped`, as its links reach it |
| `machines` | `sessions` | how many sessions on it are busy or idle, a count |
| `machines` | `system` | the commit of core its system was built from, in lowercase hex, where it says one |
| `machines` | `harness` | the commit of the harness its sessions start under, in lowercase hex, where its profile names one |
| `machines` | `lay` | `laid`, `waiting`, `followed` or `stopped`, as its holds follow the harness laid for its sessions, where its node says so |
| `machines` | `layhold` | the hold that went first on that harness, as a name, `_` where none has |
| `machines` | `laywhy` | why its lay stopped, `ended`, `absent` or `unstarted`, as a name, `_` where it isn't stopped or its node has no word for why |
| `machines` | `updated` | when its last update to its configuration's main ended, as a time, where an updater keeps one |
| `machines` | `revision` | the time of the commit its node's build was made from, where its node says one |
| `machines` | `started` | when its node started, as a time |
| `machines` | `disk` | how much of the disk holding its account's home is in use, a count of hundredths from 0 to 100 |
| `machines` | `workdisk` | the same of the disk its node's data home is on, where that is another disk |

A name is kept as a check's name is: its first 100 letters, each letter
outside a term's value kept as `_`, so a term compares with it and no
cell is told a title as its writer wrote it. The node's own machine is
`ready`, being the one that says so. Each field of a machine past
`sessions` is read from the record the node keeps of the machine,
its own from its minute's measure, so a cell that waits on a
machine's update, on a harness laid there, on its node's start or on
its disk senses the machine and asks nothing again. A field its
record lacks is left unsaid, and so is a word of the record in no
shape its field holds. `lay`, `layhold` and `laywhy` are said
together or not at all, from the record's `lay` (The Socket), so a
harness laid anew is said with no hold and no cause standing over
from the lay before: a sense of `machines/tern on=lay` is told
when the lay of a machine tern lists stops, with the hold that went
first and why, and again when it lifts: to `laid` once another
harness is laid, and to `followed` once the session that didn't
come back is present on the one laid. Only a worker machine whose
sessions run as another account than its node's says them; a node
whose sessions run as its own account says no `lay`, and a node
from before the key says none. `disk` and `workdisk` are said in
steps of 5,
at or under what is in use, and a step moves only once the disk
stands a whole step from the one last said, so a disk resting at a
step's edge is said once: `disk=70` is a disk more than 65 and less
than 75 hundredths in use. What a node held of a cell or a machine
rests as what it holds of a change does, so a node that starts again
tells no cell a line that stands as it rested, and settles a disk
against the step that rested: a disk is told at a start only where
it moved a whole step while the node was down. A cell or a machine
never ends as a change does; one the node no longer lists is said no
more, and is let go a day after it was last said, as any unit no
reader said is.

Who may ask the node for its sessions and machines is told them, so a
unit of either is open to every cell under any table, one that opens
nothing too, and no list of the table opens or shuts one. A table that
says `cells` or `machines` under `sources` is refused as one that says
`changes` is. A saying of either from a receptor is refused, `cells is
what the node says of its own records, and no receptor's to say`, and
a line the node says of itself out of shape is its own fault, said in
its log. A field of a line that this node's build names none for is
left out and the line taken, since a worker machine's node takes its
maker's lines and either may run the newer build. A sense of either
is refused as it is gathered where no line
could answer it: a unit beneath a cell or a machine, a field the
source has none of, or a term none of whose values its field could
hold or be held to: `sessions`, `disk` and `workdisk` are held to a
range, as any count is, and `updated`, `revision` and `started` as
any time is, so `machines/tern into=disk disk=70..` is told once as a
machine's disk reaches 70. `into` holds for a place's sense as for a
cell's.

The units kept of `cells` and `machines` are at most 2,048 together,
counted apart from changes and from the sources a table says, so a
busy network takes no place a change is kept in. A worker machine's
node says what it lists itself, and asks the machine that made it,
over the link, of the units its maker keeps (`cells/MAKER`,
`machines/MAKER`), as it asks of any unit no receptor here reads; a
unit of another node is told nothing yet.

A place that is no cell, as the page that shows the person his agents,
senses them at the node's socket: `{"Sense": {"senses": [...],
"after": N}}`, up to 64 senses, each as a cell says one, of
`cells/NODE` or `machines/NODE` where NODE is the node asked. It is
answered `"Sensing"`, then a line `{"seq": S, "told": [...]}` of how
each unit beneath its senses stands, each told `{"sense", "unit",
"seq", "changed": [], "fields"}`, then a line each time a unit it
senses moves, `changed` naming what moved since its last line. `after`,
the `seq` it read up to, leaves out what moved no later; one past the
node's count is read as none, as after the node began again. What a
place senses is kept in the tray as a cell's sense is, for as long as
it stays. An ask no line could answer is refused whole, naming the
sense, and the node hangs up. At most 16 places sense a node at once
through each socket; one more is taken once one hangs up. A worker
machine's session asks the same through the worker socket, in 16
places of its own, and is told only its own machine's units where a
read of the realm would tell it only its own machine's cells.
