## Realm Flows

Realms are kept apart, but a machine's configuration may open a flow: a
one-way road for text from one realm into another, such as personal
into work, which never opens its reverse. A realm's node is given the
realms its messages may go to (`--flow-to`) and those it takes from
(`--flow-from`); a crossing happens on a machine running a node of
each, between those two nodes, and nowhere else.

Only a message whose sender names the other realm crosses, sent to the
node's socket as a `Send` with a `realm`; nothing crosses by a guess
from an address no session here has. It crosses as text alone: its
`from`, `groups`, `intent`, `text` and `re`, under the id it was sent
with, and only as a `fyi`, `finding` or `question` to peers by address
(`peer.16v6f4`), since a hold or a pivot changes what other sessions do
and a group such as a quest's or `#machine` belongs to its realm. No
share, start, steer, presence, lease, machine or file ever crosses.

Both ends judge it. The sending realm's node hands a message across only
under its flow to the other realm, to that realm's node at
`<runtime>/mycelium/<realm>.sock` as `{"Cross": {"message",
"from_realm"}}`; the receiving realm's node takes it only under its flow
from the first, and only when a session of its realm, on any machine,
goes by an address it names. It writes the message into its realm's mesh
with `"fromRealm"`, so its sender can't pass for a local peer, and its
links carry it on as any message. A message it already holds, as one a
second machine of both realms crossed first, is answered as sent and
not written twice. A crossing made on one machine leaves nothing in the
realm it left.

A machine with a flow but no node of the other realm, as osprey has
none of work's, keeps the message in its own realm's mesh marked
`"forRealm"`, which no session there hears and the node lists to no
client. Links carry it as any message; a node with the flow on a machine
that runs the other realm's node hands it across as it arrives, and
every minute again while that node doesn't answer. One the other realm
refuses is said to its sender in its own realm, as a `finding` from
`mycelium@<machine>` answering it. A message waits at most the mesh's
week.

Nothing crosses back, an answer included: a crossed message can't be
answered on the mesh, since an answer is still its realm's text. Each
node keeps every crossing it judged, taken or refused, as a line of
`crossings.jsonl` in its own folder: `at`, `from_realm`, `to_realm`,
`from`, `to`, `intent`, `id`, `taken`, and `refused` (`code`, `why`)
for one that wasn't. A message judged for good there isn't handed across
again when the node restarts.
