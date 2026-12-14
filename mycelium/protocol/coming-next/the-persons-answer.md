### The Person's Answer

Nothing here is built. No node keeps what it wrote of an answer,
and no ask of a socket says whose an answer was. This page says
what a node would keep and say, and what stands today that it
would read, so that a session can tell its person's answer from
one written beside the node.

#### What Stands Today

A session asks its person by its presence: a want, with its
choices, or a look on the person's list. Whatever shows it answers
with a `Steer` whose `act` is `answer`, naming the `want` or the
`look`, a choice's `value` or the person's words as `other`, and
which showing of it as `raised` (`Steer`, The Socket).

The node the steer is asked of reads who asks. One that claims the
person from an agent's process is refused; one from the person's
own login goes, and the node says to a link that carries it that it
saw so, without which the far end refuses it (Only the person's own
login speaks as the person, The Socket).

Then the answer is a file in the session's inbox, and the session
reads the file. The inbox is a folder of the account the session
runs as, so any process of that account can write a file of the
same shape there, and the session can't tell the two apart. For
most answers that harms nothing. For a yes to something a session
may not grant itself, such as posting in its person's name, it
leaves the session two roads: trust any file, or ask at its own
terminal alone, which is no road for a person who answers from a
list on another machine.

#### What a Node Keeps

A node keeps a line of each answer it wrote for the person: one
whose asker it read as the person's own login at its own socket,
or, on a machine where no person works, one its own end of a link
handed it marked `proven`, the link's key having proved the other
end the machine that made this one and that machine's node having
said it saw the person ask, as a carry is believed today (`Steer`
and `proven`, The Socket). Of any other answer it keeps nothing.

Today the end of a link writes a steer it carried into the inbox
itself, and its node never hears of it. For an answer that claims
the person it would ask its node instead, as it asks it to tell a
carry, and the node would write both the line and the file; any
other steer it writes as it does now.

The line is written before the inbox's file, in a book beside the
book of starts, and holds the session's id and the address the
steer named, the `want` or the `look`, `raised` where the answer
said one, the `value` or a hash of the words, when the node wrote
it, and the machine that handed it on where one did. The hash is
the SHA-256, in 64 lowercase hex digits, of the bytes of `other` as
the inbox's file holds them, then one line feed, so a session
hashes what it read and compares. None of the person's words is
kept. How many lines the book holds and for how long are
RETRIES.md's to say once it is built.

#### What a Session Asks

A process in a hold asks its own node
`{"AnsweredOwn": {"want": "<id>"}}`, or the same with `look`, and
`"raised"` where the showing it asks of has a count. The node finds
the hold as `EndOwn` finds it and answers only of the session that
hold runs, so no session reads another's (The Worker Socket). A pi
host that holds several names the conversation beside them.

It is answered from the newest line the book keeps of that session
and that want or look, and of that showing where one is named:

```json
{"Ok": {"AnsweredOwn": {"by": "person", "want": "<id>",
  "raised": 2, "value": "<choice>", "at": 1797226128000,
  "from": "<machine>"}}}
```

`value` is the choice given, or `words` the hash where the person
gave words; `at` is when this node wrote the answer, by its own
clock; `from` is the machine that handed it on, left out where the
person asked this node itself. Where the book keeps no such line
the answer is `{"Ok": {"AnsweredOwn": {"by": "unknown"}}}`, which
says nothing of whether a file lies in the inbox, and a reader
takes anything it doesn't know in `by` as it takes `unknown`. A
node from before the ask answers it as no ask of the worker
socket, and the session does as it does today.

A session that reads an answer in its inbox to a want only its
person may answer asks, and takes the answer as the person's only
where the node says `person` of the same want, showing and value.
Any other it lets lie, and the want stands for the person to
answer.

#### What It Proves

`person` says what the node read and no more. On a machine where
sessions run as the person's own account, the reading keeps an
agent from answering as the person by habit or mistake, not one
set on it, as The Socket says of every steer. On a machine where
sessions run as an account of their own, no session opens the
node's socket as the person or speaks for its link, so there the
word is as good as the reading on the machine the person answered
at, and no better. A machine where no person works and sessions
run as its node's account believes no `proven` today; whether it
keeps a line there, and says so in `by`, is among what is not
settled.

It is no word on who is behind a session's start, which a start's
`asked_of` says (`StartedOwn`, The Worker Socket), and no word on
what the person read before answering.

#### What Is Not Settled

| Question | What stands today | What would settle it |
| --- | --- | --- |
| An answer between two machines neither of which made the other | A node takes the person's word from its maker alone | A proof a node gives another that its asker is the person |
| A session carried between its answer and its ask | The book is its machine's own | The line carried with the session, or the want shown again and said so |
| An answer given where the person has no login, such as a phone | No node hears one | A surface there that a node can prove |
| A machine with no person whose sessions run as its node's account | Its node believes no `proven`, so it would keep no line and every answer there would read `unknown` | A word in `by` for a link's end told only by its unit, or sessions there run apart |
| Whether a look needs it | A look takes a choice of its own and never words | The harness's word on which looks grant what a session may not |
| A panel of a hosted conversation answered from a list | It is taken to be answered at the pi host's own socket, which nobody has walked | The harness's read of that road |
| [A session's agent](a-sessions-agent.md#a-yes-that-is-the-persons) with no screen | Its `answer` is ruled by the same two proofs | That page's `Say` writing this book's line |
