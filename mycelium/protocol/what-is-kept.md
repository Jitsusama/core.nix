## What Is Kept

Every record has one of these shapes, and its shape says how it crosses
between machines:

| Shape | Records | How it crosses |
| --- | --- | --- |
| Written once by id | messages | each machine holds the union of all |
| One writer | a session's presence, what a machine is | only its own machine writes it; others hold copies |
| Shared files | a shared quest's record | each machine holds the same, settled as below |
| This machine's own | read markers, the queue, what is said to `#machine`, held sessions, what a worker's node kept of the quests it read from the machine it hangs from, its count of the reads it answered from a copy | never |

Since nothing has two writers, no machine waits on another to agree, and
a machine asleep only means its records arrive when it wakes.

A message to the mesh's machine-wide group (`#machine`, or its older
names `#all` and `#global`) stays on its machine, and so does an answer
to one: a hold before skiff reboots means nothing to the Mac's sessions.
A message that says it `bears` a line the person typed stays on the
machine its session runs on until that machine's node has judged that
it may leave, and for as long as it judges that it may not (The Socket).

A machine has one mesh, so it belongs to one realm, recorded in
`~/.local/state/mycelium/realm` the first time a node or one of the
machine's own commands runs there. A link from another machine settles
none, since its key pins a realm of the dialler's choosing: it joins
only the realm already recorded. Where none is, an empty record
included, it waits for this machine's node to record one, for what is
left of the twenty seconds it gives that node to say where it keeps its
folders, since a worker machine's link can come in before its node has
started and a link refused before its hello is dialled again up to ten
minutes apart, and is refused if none is by then. A link that waited,
and was given no name, waits out the rest of the twenty for the name its
node records. A node records it before its realm, so such a link finds
it at its first look where its node settled the realm. Where one of the
machine's own commands did, no node may have recorded a name yet: the
link looks again, and goes by the system's name if none is recorded by
then, as a link that never waited does. Another realm is refused at
once, so nothing of one realm reaches another but the text a flow lets
across (see Realm Flows).
