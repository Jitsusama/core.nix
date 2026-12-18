# `person_needs`

`person_needs`: read what waits on the person across the machine,
so every window he is in shows what the launcher shows (Joel, 24
November: "any interface i'm in should be directly engagable to a
meaningful level"). It lists every cell needing him, the oldest
session first, from `mycelium cells --standing needs-you -o json`
(`lib/mesh/needs.ts`), the one way the surfaces table names. A row
says how long its ask has waited only where the node's line says
when the ask began, in its `asks_since` or, from a node before that
field, in its `want`; the line's `since` is when the
session began, so a row with no such time says no wait at all, and
the record a model queries names that time `sessionSince`. Then
come his looks still standing, newest first, then what he said to
sessions from outside their windows in the last day, from
`mycelium said` (`lib/mesh/said-to.ts`), each answered, being
worked on, not taken up yet, ended with no answer, taken by nothing
(an answer of his that nothing waited for any more), put in its
prompt, or sent with its answers not followed here (a word whose talk
didn't open on this machine, which nothing here will mark). Then
come the to-dos sessions have waiting on him, those ready first and
then the longest raised first, read on every machine from the node's
list of its sessions, `mycelium sessions -o json`, whose record of
each holds its presence and so its `toDos`
(`lib/mesh/person-to-dos.ts`): what each is, the session that says
it and its machine, and how long since that session first raised it,
the to-do's own time and never the read's. Each is said once: a key
two sessions say is the first's, and one this machine's own files
list under Needs You is left to that list. A to-do is listed only
while a session says it: one settled, one its session names as held
no longer, and one whose session ended or has another hypha loaded
are not, and nothing here keeps one between reads as the desktop's
to-do daemon does. One his word stands on, done or put off, is left
off and counted in one line. All are cited through
the result store ([`tools/person.ts`](../tools/person.ts)). It only
reads. A part it couldn't read (the node refused, its run was
stopped, its listing held no line it reads, or the look list was
unreadable) is said as unread, never as nothing waiting, and a
model sees only the first 80 characters of each thing he said.
`/needs`, which only he types, lists the same and takes the act he
picks ([`needs-command.ts`](../needs-command.ts)): a cell's want, or
something he said, goes
to that cell by the map's link, `mycelium:cell/<address>@<machine>/go`,
where he answers it, since the node takes a person's word from no
agent process. An ask of a session this machine's node holds only
a relayed record of, as a cloud machine's session listed on a
laptop's node, is answered on the machine the session runs on and
not here: the node's record of such a session says where it was
relayed from, `presence.relayedFrom`, and the cell's row names its
session's `id` (`lib/mesh/relayed-sessions.ts`). Its row reads
"needs your answer · on MACHINE", its wait unmoved, and neither the
row, what a pick shows nor the record a model queries holds the
answers it offers, since none can be given here. A pick goes to its
window where this machine has a display to open one on; where it
has none the row ends "not opened from here" and a pick does
nothing. Where the node's sessions can't be read, every ask is
drawn as it was listed. It says "Nothing waits on you." only when every
part was read, and warns of each part that wasn't. A look opens,
shown with its target, only by a web address for a pull request,
page or diff and by an absolute path for a file, marked opened as the launcher marks it,
or clears as "cleared by you", or goes to the cell that pointed.
A to-do offers what the launcher's row offers, where this machine
can do it. Mark it done sends the ask the desktop's to-do daemon
laid on that to-do's record back to the daemon as given, so the
daemon keeps his done and hands it to the to-do's session through
the node (`lib/mesh/to-do-desk.ts`); it is offered only where a
daemon answers at `daemons/to-do.sock` in the runtime folder and its
record bears the act, which it does once the launcher gave the
daemon its words. Where the daemon answers that the to-do changed
or left since the list was read, the list is read again and shown,
and he is handed no command. Put it off keeps his word in
`to-dos/words.json` under the harness's state, by the to-do's key
with when it was raised and a digest of what it says
(`lib/mesh/to-dos-put-off.ts`), and gives the daemon its put-off too
where the record offers one; a put-off the daemon refuses is kept
here and said as on this list alone. Nothing lets that word go for
its age: it stands until the to-do is raised anew, said in other
words or turned ready, as the launcher's does. On
a machine with no to-do daemon, as a Mac or a cloud machine, the
to-dos are listed all the same, a put-off is kept, and a done is
said in the to-do's own session, which Go to its session opens.
What it does not do: a put-off given here is not told to a launcher
whose daemon started again since, and one given in the launcher is
known here only while that daemon's record says it.
`/cell ADDRESS [go|hold|wake]`, also typed only by him, goes to
another cell by the same link, on the machine the node says runs
it, or steers it a `pause` (hold once its turn ends) or a `resume`
(wake and carry on) through the node ([`cell-command.ts`](../cell-command.ts),
`lib/mesh/cell-steer.ts`). Those steers are signed with this
session's address, never as the person, which the node refuses from
an agent's process. The session one reaches takes it as a cell's
([Pause](pause.md)): a hold holds it, and a wake lifts
a hold a cell put, never a pause he put himself, which nothing sent
from a session can prove he typed. The wake is sent all the same,
and the cell says in its own window why it left one; where its
presence here names no cell as holding it, `/cell` adds that the
wake is left if he paused it himself, and to wake it from the
launcher or talk to it. A session on code from before a cell's steer
was taken sets either aside, and `/cell` can't tell. A resume wakes
a cell parked on this machine.
