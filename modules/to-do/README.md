# The To-Do Daemon

What only Joel can do, held ready for the shell: a Rust program, `to-do`,
that reads the to-dos each session wrote to `mission/waiting`, finds one
done or ready by itself by running its check and hearing its signal, and
answers over `$XDG_RUNTIME_DIR/daemons/to-do.sock` in version 1 of the
shell's [daemon interface][daemons]. [`src/main.rs`][main] says what it
reads and when, [`src/stream.rs`][stream] what each record holds, and
[`src/interface.rs`][interface] its kinds and the asks of its own.

Given a mycelium node's socket (`--node`), it also lists the to-dos that
sessions on other machines say of themselves, beside this machine's
([`src/far.rs`][far]). A key the folder says stays the folder's.

A session that ends, parks, loads another hypha or leaves the node says
its to-dos no more, and nothing in that says one of them no longer waits
on Joel. So each one listed is kept, in the file `--far` names
([`src/far/kept.rs`][kept]), until its own session takes it back.

Where that session's presence names the to-dos it still holds
(`toDosHeld`, each as `<hypha>:<id>`, 64 at most), the to-do is judged
by that alone: it leaves where it isn't named and stays where it is,
whether the session runs, is parked or has ended. A session that settles
its to-do and ends in one writing of its presence so takes it back, heard
at that moment or not.

A session whose presence names none of that is judged by what it is
heard to say: running with the to-do's hypha loaded and saying fewer
to-dos than a presence holds, it says them without it. While it goes on
running the to-do leaves at the second such saying running. Where it
says them without it once and then ends, parks or is heard no more, that
one saying was its taking back. The first saying heard under a new start
of its process (its presence's `began`) counts for nothing, since a
session says none in the moment it starts. A session says only its own,
so no other session's silence takes one back.

A session carried to another machine keeps its name and address, but
brings only the to-dos of the hypha it has loaded. So once its record
sits on another machine than a to-do was last said from, or a second
record of its name and address runs on one, nothing it names or says
takes that to-do back, there or back on the first machine, until it
says the to-do or names it as held where it runs
([`src/far/kept/stands.rs`][stands]). The file keeps that it was
carried, as `carried`.

The file is this account's alone (mode 0600), holds
each item as the daemon laid it, and is laid again as it is read, so
nothing written into it names a check to run or a file to look for.

While no session says a kept to-do its record's `item.owner.state` is
`ended` where its session's record reads ended, `unheard` where the
node holds no record of that session or says it out of reach, and
absent where that session is heard and in reach but in no state to say
it: parked, with another hypha loaded, or saying sixteen others.

His done on a to-do a session elsewhere said is kept beside it in that
file, as `done`: `of`, who said the to-do; `raised` and `said`, the
saying he answered; `at`, when he gave it, in milliseconds; `owed`,
whether it is still to be handed to its session; `rests`, whether
it waits for a session that has ended; `id`, the name its send
bore, while it is handed over and its session has said nothing of it
([Taken or Turned Back](#taken-or-turned-back)); `known`, how its
to-do was known done as he gave it, where it said; and `borne`, there
and true where it was borne on to that saying
([A Done Stands Through a Saying](#a-done-stands-through-a-saying)).
It is his word again as the daemon starts, so a row he answered stays
answered through every start. That a session turned his done back is kept beside the to-do
too, as `turned`: `of`; `raised`, when its session raised it; `asked`,
what it asked of him then; `at` and `last`, when it was first and last
turned back, in milliseconds; `why`, the session's own; and `times`.
Those answered and still owed are one line to read:

```sh
jq '.kept | to_entries[] | select(.value.done.owed)
  | {key, of: .value.done.of, at: .value.done.at, rests: .value.done.rests}' \
  ~/.local/state/to-do/far.json
```

What it does not do:

- A session carried to another machine that did bring a to-do, and
  settles it before this machine hears it say or name the to-do there,
  leaves it standing until he answers it.
- A session whose presence names none it holds, as one on a harness
  from before that naming, that settles its to-do and ends inside one
  writing of its presence is never heard to say its to-dos without it:
  its to-do stands, its owner `ended`, until he answers it.
- Such a session reloaded in place keeps its process, so its first
  saying after reads as a later one: parked or unheard before it says
  its to-dos again, it loses its to-do, which is listed anew when it is
  heard.
- A done that rests for a session that has ended is handed to a session
  that says that saying of the to-do as its own, the same count and the
  same words, or else to the session that has the to-do's hypha loaded
  and says no such to-do, where its presence names the to-dos it holds
  (`toDosHeld`): a harness that names them takes such a done, and one
  from before may mark it lost. That one's harness tells its session
  of it in words, with the to-do's id and none of its words.
- At most 256 are kept that no session says, his answered ones among
  them. One more lets go the one unsaid longest, and the journal is
  told how many went.
- His put-off on one is still kept in memory alone.
- A kept to-do whose key the folder comes to say is let go once no
  session says it, and doesn't come back when the folder's settles.
- The journal is told of each to-do listed, kept, said again and gone,
  by its id, its hypha's and its session's address, 512 lines a run at
  most.

A to-do of the folder's that names another machine of the realm, by the
name the node gives it, waits on no signal here: this machine's boot,
switch or sign-in says nothing of that one. A name that is no machine's
is taken as this one's, and until the node has said the realm's machines
no to-do that names one waits on a signal here.

## Records

A to-do's record is `to-do:<hypha>:<id>`, with `item`, `verdict`, `joel`,
`state` and `order` as [`src/stream.rs`][stream] says them. Given the
launcher's words it carries `acts` too, each with the ask that does it.

No ask is answered before the daemon's first telling: its socket is
held from the start and nothing is taken from it until the records
stand. So a watch opened as the daemon starts waits, and holds every
standing to-do once answered; answered sooner it held none, and a
surface took each to-do told after for a new one.

`rose` is on the record of a to-do, the folder's or a far one, while
its `state` is `now`, and says why it came to wait on him
([Why a To-Do Rose](#why-a-to-do-rose)). A record that bears none is no
rising: its row stood before the daemon kept why.

`far` is true on the record of a to-do a session on another machine
said, whoever that is, and on no record of the folder's.

`of` is who says a to-do: the address its session goes by, a slash, and
the name the session says of itself, as `SKIFF1/s-skiff`. Both are the
session's own words as the node hands them on, so `of` tells apart
sessions that say different ones and no more: one that says another's
address and name is read as that one. A record that says it is of a
to-do a session on another machine said, and each of its acts' asks says
the same `of`, beside `said`: what its row shows as the record is told,
the count of this saying and then the ten things a to-do says that a
put-off is held to ([`src/stream.rs`][stream]'s `SAID`). Where he does
it and how it clears are not among them. A surface sends `said` back as
it was given and reads nothing in it.

A record without `of` is the folder's own. Where a session gives no
address of an address's shape (at most twelve letters and digits, which
a session that goes by its id alone doesn't give) or no name, that half
of `of` is empty, and of its `acts` the record bears the put-off alone:
a done on it could be told to nobody.

`state` is `cleared` on the record of a to-do his clear stands on and
nothing found done: it is in none of his lists, is never `ready`, and
is no done. `waiting:summary` counts such to-dos as `cleared` while
there is one, apart from `now`, `later` and `done`.

`back` is on the record of a to-do his put-off or his clear stands on,
the folder's or a far one, and on no other: `ask` is the ask that takes
that word back, whole, a far one's with `of` and `said` as its acts'
asks have them ([Acts](#acts)). A surface sends it as it was given, and
reads from its being there that the to-do is his to bring back. `clear`
is on the record of every to-do that is neither done nor cleared: `ask`
is the ask that clears it, given the same way. Neither needs the
launcher's words, so each is there with or without `acts`.

`owed` is on the record of such a to-do while a done of his has not
reached the session that says it for a minute ([Retries](#retries),
[`src/acts/owing.rs`][owing]):
`since`, when he gave it, and `machine`, where that session runs, left
out where the node names none, and only on the saying his done stands
on, in the words it stands on. The record reads as waiting again
meanwhile; the launcher takes `owed` as his done kept, so its row stays
away and History says it hasn't reached its session. Its `done` act,
asked all the same, sends the done anew. One whose done was borne on
to a saying he never pressed bears `owed` too and stays done
([A Done Stands Through a Saying](#a-done-stands-through-a-saying)).

A to-do whose session has ended is told done from his done on, and its
record says where that done stands: `resting`, with `since`, while no
session has its hypha loaded and it is sent nowhere, and `owed`, with
no `machine`, once it is owed the session that has and a minute
unsent. Told done alone it would read as one its session took (DM2UB0,
2026-12-18).

`turnedBack` is on the record of such a to-do once its session turned
a done of his back, for as long as the to-do is raised as it was then
and asks the same of him ([Taken or Turned Back](#taken-or-turned-back)):
`at`, when it was first turned back, which never moves; `last`, when it
last was; `times`, how often; and `why`, that session's own words for
the last, 200 characters at the most and empty where it gave none. The
to-do waits on him again, and its `done` act sends a done anew.

## Acts

`{"ask": "act", "act": "done" | "notNow", "item": "<hypha>:<id>"}` keeps
Joel's word on a to-do and is answered `{"done": true}` once kept, or an
error ([`src/acts.rs`][acts]).

- With no `of`, the act is on the folder's to-do and is kept in
  `mission/settled.json`, whatever the key is told as at that moment.
  Where a session on another machine says that key just then, the
  journal is told, once a run. His done there is owed the session
  that says the to-do too
  ([His Done on the Folder's](#his-done-on-the-folders)).
- With `of` and `said`, as the record's ask gives both, the act is on
  the to-do that one says, as it says it now. A put-off is kept in the
  daemon's memory alone until the daemon starts again, and a done
  beside the to-do in the file `--far` names, where one is given. Each
  is told only of that one's to-do and only of that saying of it: its session
  counts each time it says the to-do anew (`item.said`), and one said
  anew waits on him again, but for one whose done no session is known
  to have taken
  ([A Done Stands Through a Saying](#a-done-stands-through-a-saying)).
  A session that gives no count says 0 each
  time, so one it says anew in the same words reads as the saying
  before. A done is told only while the to-do still says the words it
  was given on, ready or not. A done is handed to its session through
  the node ([Retries](#retries)); a put-off is told to nobody.

The launcher keeps his word on such a to-do in a file of its own, since
the daemon keeps it only until it starts again, and gives it anew
wherever the record doesn't say it
([`modules/quickshell/WaitingAfar.js`][afar]). It holds his word to the
to-do's words and when it was raised, never to the count: its row comes
back only for one raised anew or said in other words.

His word on the folder's to-do holds under the raising it was given on
while the to-do asks the same of him: its title, its steps, the time it
is for, its deadline and how it is known done
([`src/settle.rs`][settle]). `mission/settled.json` keeps that beside
the word:

- `done` is each to-do's key and when he said it done, in milliseconds,
  as every reader of it has read it.
- `doneOn` is what the to-do asked at that done: `said`, `done` where
  it says how it is known done, `at`, the same moment, and `raised`, the
  to-do's `raisedAt` or null. An entry is read only while its `at` is
  the one `done` holds for the key.
- `notNow` is his put-off: `said`, `done`, `at` and `raised`, the same.
- `cleared` is his clear: `said`, `done`, `at` and `raised`, the same.

A to-do raised anew since his word waits on him again, and its record's
`joel` says `anew`, but for a done no session is known to have taken
([His Done on the Folder's](#his-done-on-the-folders)); beside `anew`
it says `untold` where nobody could be told that done. One that asks
otherwise under the same raising
waits on him again too, and `joel` says `"current": false` and, as
`changed`, what of its ask reads otherwise. Why it waits and how long
it takes are not of its ask, so rewording those brings nothing back. A
done with no `doneOn` of its moment, as one kept before this, holds
whatever the to-do asks until it is raised after that done, and a
put-off with no `raised` holds through any raising.

### His Clear

`{"ask": "act", "act": "clear", "item": "<hypha>:<id>"}` keeps his
clear on a to-do: he will not do it, and it is told done to nobody
([`src/acts/clear.rs`][clear]). It is asked, answered and refused as a
`done` or a `notNow` is, and is a word of its own beside them, written
before it is answered:

- With no `of`, in `cleared` in `mission/settled.json`.
- With `of` and `said`, in `cleared.json` beside the file `--far`
  names, a file of the daemon's own, by the to-do's key and who says
  it, with what it asked and the count of the saying he saw, so it
  stands through the daemon starting again. Where no `--far` is given
  the act is `refused`, in words that say so and that a put-off needs
  no file, and nothing is kept: a clear held in memory alone would
  bring every cleared row back at a start. A clear on a to-do still
  told is never let go for room, since its row would come back for no
  reason he gave; those are bounded by the to-dos told. Past 256 kept,
  only clears whose to-do is told no longer are let go, the one kept
  longest first, and the journal is told: `todo: his clear on
  "<hypha>:<id>" was let go for room`.

A clear drops no other word of his. The to-do's `state` is `cleared`
while the clear stands and nothing found the to-do done; a done of his
that stands is his word over it; and of a clear and a put-off the one
he gave later is his word.

A clear holds to what the to-do asks of him and to no raising: the same
asked anew, by the folder's `raisedAt` or a far one's count, stays
cleared. One that asks otherwise waits on him again, and `joel` says
`"said": "cleared"`, `"current": false` and what `changed`. A clear on
a far to-do is told for as long as the session it was given for says a
to-do under that key.

The journal is told one line of each: `todo: he cleared
"<hypha>:<id>", not done`, or `todo: his clear on "<hypha>:<id>" was
not kept:` and why in a few words.

#### Its Owner Told

A clear settles nothing, so the session that raised the to-do is told,
or it would rest on a row he will never answer
([`src/acts/owner.rs`][owner], [`src/tells.rs`][tells]). Where the
daemon follows a node, the node is asked to steer that session by the
address it goes by, the folder's to-dos' too, with his answer to the
to-do as his done goes, here of another value:

```json
{"act": "answer", "want": "to-do:<hypha>:<id>", "from": "joel",
 "value": "cleared", "raised": 2, "at": "2026-12-14T03:31:00.000Z"}
```

`raised` is left out where the session gives no count. A harness takes
it as cleared and not done: nothing is settled and nothing granted.

- It is owed from the telling after the act, once for each saying. The
  same said anew stays cleared, its owner is told `cleared` again, and
  the journal one line: `todo: "<hypha>:<id>" was said anew, the same,
  and stays cleared`.
- It is never let go for being untold. One the node didn't hand over is sent
  again as a done is, sooner when the node says its session again, and
  each 300 s at the slowest. At the sixth send not handed over the
  journal is told `todo: his clear on "<hypha>:<id>" is not yet told
  its owner`, once, and it stays owed. It never comes back to him for
  being untold.
- Where its session has ended it is owed the session that has the
  to-do's hypha loaded, and while none has it is sent nowhere and stays
  owed.
- What is owed and what was told is kept in `owners` in `cleared.json`,
  so one not yet told is owed again after a start and one told is not
  told twice. With no `--far` it is held in memory alone.
- A clear he takes back, or whose to-do asks something else and so
  waits on him again, has its owner told `"value": "uncleared"` where
  that owner was told of the clear, and nothing where it wasn't. That
  word is his too, so it is owed as the clear is: kept in `owners`
  until it is handed over, sent on past the sixth send, which the
  journal is told once (`todo: his taking back of his clear on
  "<hypha>:<id>" is not yet told its owner`), and never let go for
  being untold. A to-do he clears again meanwhile owes its owner the
  clear alone.
- An entry in `owners` of a to-do still told is never let go. Past
  256, those of to-dos told no longer go, the longest kept first, one
  that owes nothing before any that is owed. A word let go before it
  was handed over is his word undelivered: the journal is told one
  line naming its to-do and its session (`todo: his clear on
  "<hypha>:<id>" was let go for room before its owner, the
  session <address>, was told`, or `his taking back of his clear
  on`), and it is counted.
- A to-do whose session gives no address and name has nobody to tell,
  and a daemon that follows no node tells nobody and counts none.

Once an hour the journal is told `todo: clears owed their owner: N`,
`todo: clears taken back owed their owner: N` and `todo: clears owed
their owner let go for room: N`, the last counting those let go since
it was last said.

### A Word Taken Back

`{"ask": "act", "act": "notNowBack", "item": "<hypha>:<id>"}` takes
his put-off on that to-do back, and `"act": "clearBack"` his clear.
Each is answered `{"done": true}` once the word is dropped, or an error
([`src/acts/back.rs`][back]). Only his own act does it, on one to-do at
a time.

- With no `of`, the folder's leaves `notNow`, or `cleared`, in
  `mission/settled.json`, whatever it was given on, and nothing else in
  the file moves.
- With `of` and `said`, a put-off on one a session on another machine
  says leaves the daemon's memory, and a clear leaves `cleared.json`.
  No session is told of a put-off taken back.

The to-do is then told by what else he said of it, by the rules above:
with no other word of his it waits as one he never answered; a done of
the folder's that stood under the put-off is his word again, so one
whose ask changed since that done waits again saying what changed; and
a put-off that stood under the clear is his word again, so the to-do is
back where it stood. A done on a far to-do does not stand under a
put-off given after it.

It is refused, with nothing changed, by the first of these that holds:

1. `not-told`, of an act with `of`: his word on that one's to-do is
   kept, and no to-do is told under the key by now, as while its
   machine is out of reach and nothing kept the to-do here. His word
   stays, and is taken back once the to-do is told again.
2. `unknown-item`, `bad-ask` and `changed`, as for the acts below.
3. `refused`: of an act with no `of`, the daemon was given no file to
   keep his word in, or `settled.json` holds no object or couldn't be
   read or written; of a `clearBack` with `of`, `cleared.json` couldn't
   be written.
4. `no-not-now`, or `no-clear`: no such word of his is kept on the
   to-do.

The journal is told one line of each: `todo: he took back his not-now
on "<hypha>:<id>"`, or `todo: his not-now on "<hypha>:<id>" was not
taken back:` and why in a few words, and the same of `his clear`. What
it does not do: it drops the word the daemon keeps and no other, so a
surface that keeps his put-off on a far to-do in a file of its own, as
the launcher does, drops that itself or gives the put-off anew.

### Refusals

A `done`, `notNow` or `clear` that can't be kept keeps nothing and is
refused, by the first of these that holds:

1. `unknown-item`: the daemon tells no to-do under the key by now.
2. `bad-ask`, of an act that names `of` or `said`: either is missing,
   empty or no text. No press mends it: what sends an act sends both as
   the record gives them, and neither where it gives none. The journal
   is told of the first in a run.
3. `changed`, of an act with `of`: another says the to-do under the key
   by now, the folder among them, or its row shows another saying or
   other words than the act names. The act is asked again from the row
   as it reads now, where that row still offers it.
4. `refused`, of an act with no `of`: the daemon was given no file to
   keep his word in.
5. `bad-act`: the act is none of `done`, `notNow`, `clear`,
   `notNowBack` and `clearBack`, or is a `done` on a to-do whose `of`
   has an empty half.
6. `refused`: of an act with no `of`, `settled.json` holds no object, or
   couldn't be read or written, the latter two in the system's words;
   of a `clear` with `of`, no `--far` was given or `cleared.json`
   couldn't be written.

`{"ask": "settle-look", "look", "state", "how"}` keeps his word on a
look in the look's own file, answered the same way.

## Looks That Leave

A look the daemon served as waiting and serves so no more is said to
the journal once, as information: `to-do: look "ID" left: WHY`
([`src/history/left.rs`][left]). A look waits as History reads it:
whole, its file saying `waiting`, not past its `expiresAt` and not three
days old. ID is its session's word, quoted as handed text; WHY is the
daemon's own, for how the look's file stands as it leaves, or the clock:

| WHY                        | The look's file, or the clock               |
| -------------------------- | ------------------------------------------- |
| `read by the person`       | `opened`, or resolved as `seen`             |
| `answered by the person`   | resolved as `answered: …`                   |
| `cleared by the person`    | `cleared`                                   |
| `its session took it back` | `taken back`, or `its session carried on`   |
| `it was replaced`          | resolved as `replaced`                      |
| `its session ended`        | resolved as `its session ended`             |
| `its hypha ended`          | `its hypha ended`, once `its quest ended`   |
| `its change merged`        | resolved as `merged`                        |
| `its change closed`        | resolved as `closed`                        |
| `its change was reviewed`  | resolved as `reviewed by …`, who unsaid     |
| `it expired`               | `expired`, or waiting at its `expiresAt`    |
| `it went quiet`            | waiting three days after it came            |
| `cause not known`          | gone, no longer whole, or saying else       |

A look pointed at again waits again, and is said again as it leaves.
It is a line alone: no row, bell or wording moves by it.

What it does not do:

- A look that left while the daemon wasn't running is never said:
  which looks waited is kept in memory alone, and one already done
  with as the daemon starts was never served by it as waiting.
- A look that leaves and waits again between two readings of the
  folder is not said to have left.

## Rows Drawn

`{"ask": "drawn", "item", "of", "said"}` is the launcher's word that it
drew the row of a to-do a session on another machine said, `of` and
`said` as that to-do's record gives them in its acts' asks. It is
answered `{"drawn": true}`, or refused as an act that names `of` is:
`unknown-item`, `bad-ask` or `changed`, and then nobody is told.

Only on that word is the to-do's session told that its to-do is laid at
the person's side ([`src/laid.rs`][laid]): the node is asked to steer
it with the act `laid`, the to-do's key as `want`, the count of the
saying drawn as `raised`, `from` the machine and `by` its to-do
program. A to-do the daemon reads and tells, which no launcher says it
drew, tells its session nothing.

- Once for each saying in a run of the daemon, however often its row is
  said drawn; a session that gives no address, no name or no count of
  its saying is told nothing.
- One not handed over is sent again with the waits a done has, six
  times in all, and then no more for that saying.
- One the node refuses under a code other than `refused` is sent no
  more at once: it was refused for what it says, as a node from before
  the act may.
- It rests while its session has ended, and ends once that session says
  that saying no longer.

The journal is told of each word handed over and of each given up on.
A session never told asks the person itself.

## Why a To-Do Rose

A surface that rings as a to-do comes to wait on him had to remember
what it rang for, and to guess from two tellings why a row was back.
The daemon tells every record and reads his word on each, so it says
why itself ([`src/rose.rs`][rose]), and a surface rings for a rising it
finds unspent and remembers nothing. A rising is a to-do coming to
`now`. Its record bears `rose` for as long as it stays there:

- `at`: text, a token of that rising, read by equality alone.
- `why`: one word of the table below.
- `changed`: with `changed` alone, what of its ask reads otherwise,
  among `title`, `steps`, `at`, `deadline` and `done`.
- `from`: the record key it was told under before: with `renamed`,
  and with `again` where it was renamed under his word.
- `spent`: true once a surface said the rising noticed, and on every
  `renamed`; absent otherwise.
- `untold`: true on an `again` of the folder's, raised anew after his
  done, where nobody could tell its session that done
  ([`src/rose/untold.rs`][untold]); absent otherwise. The row is back
  for a thing he did, and this says why.

| `why`        | The to-do                                             |
| ------------ | ----------------------------------------------------- |
| `new`        | is first told, or first ready after its owner held it |
| `again`      | is said again after it was done or he put it off      |
| `changed`    | asks otherwise than under his done or his put-off     |
| `renamed`    | is one told before, under another id; the same to-do  |
| `ready`      | stood under now before, and is ready again            |
| `back`       | asks the same, his put-off on it taken back           |
| `owed`       | waits again, his done on it a minute unsent           |
| `turnedBack` | had his done turned back by its session               |

`again` is a folder's to-do raised anew (another `raisedAt`) after his
done, his put-off or a done the daemon found, a far one said again
after its session took his done or raised at another time after his
put-off, and one renamed under his done or his put-off, which sheds
his word with its key: its session said it again, and `from` names
the key it had. `back` is also a far to-do he put off that its session
says again under another count, raised when it was and asking the
same, since his put-off is told only of the saying it was given on; a
start that forgets that put-off is no rising, as below.
An `again` that says `untold` is told the journal too, one line for
each such return, which opens `the to-do <id> of <hypha> waits on the
person again though the person marked it done`. A row back so that is
not ready for a while and then is rises again under that raising,
which is the return it was: the journal is told nothing more.
`turnedBack` is said as its session turns a done back, each time, and
never for the mark of an earlier turning that still stands on the
record. `rose` does not move while the row stays under now, whatever
else its record comes to say, but for a done turned back on a row
already there, which is a rising of its own.

A to-do renamed, one the same session says under another id, raised
when the one that left was and asking the same, is the same to-do. It
keeps a rising no surface noticed yet, as it was, so no notice is lost
to a rename; with a rising noticed, or none, it says `renamed`, spent.
A key another session takes is the same to-do only where it is raised
when it was and asks the same, as a session that took up its hypha
says it; otherwise, and where a session elsewhere takes a key of the
folder's or the folder one of theirs, it is another, and rises `new`.

`{"ask": "noticed", "item", "at"}` is a surface's word that it noticed
the rising `at` of the to-do `item`, by a notice it gave or one it
withheld. It is answered `{"noticed": true}`, and the record says
`spent` from then; said again, it is answered the same. It is refused
`bad-ask` where either is said in no words, `unknown-item` where no
to-do is told under the key, and `changed` where the record bears
another rising by now, or none: the surface reads the record again.
What else the ask says, as `of` and `said`, is not read.

The book is each to-do as it was last told, kept in the file `--rose`
names and read as the daemon starts, so a row that stood under now as
the daemon stopped rises for no start, and no notice is spent by one;
without the flag it stands in memory alone. A to-do told no longer is
kept, 512 of them at the most, so one that comes back raised when it
was and asking the same keeps the rising it had.

What a start of the daemon alone makes of a to-do is never a rising
([`src/rose/start.rs`][start]), so the record can be the one keeper of
a to-do's bell. A start tells some rows otherwise for a while:

- One made ready by a check is held until that check first ends, and a
  done owed its session is late only a minute after. A row the book
  has under now, told after a start as not there yet with nothing of
  its ask or his word moved, stays in the book as it was until it is
  told under now again, or told otherwise.
- His put-off on a far to-do is kept in the daemon's memory alone, so
  a start tells that to-do under now until a surface that keeps the
  put-off gives it anew. A far to-do the book has put off, told after
  a start under now with no word of his and nothing else of it moved,
  stays in the book as it was and its record bears no `rose`, until
  it is told put off again, or told otherwise.
- Where no book is read, what is told first stood before it, and one
  a check makes ready is held then. It stood before the book all the
  same: it bears no `rose` as that check's first end brings it under
  now. One whose check first says it waits rises `new` once it passes.

The file is this account's alone, and nothing read back from it is
taken on trust: one cut short, of another version, or holding an entry
the daemon would not write (a name that would end a line of the
journal's, a `why` that is none of the eight) is no book, and the
journal is told so once. A book that can't be written stands in
memory, is tried again at each telling, and the journal is told once
as it fails and once as it is written again; one past the 8 MiB a
start reads back is not written.

The journal is told of each to-do of the folder's as it is listed and
as it leaves, in the words a far one's lines open and close with
([`src/far/kept.rs`][kept]), so one reader counts both. One listed is
`the to-do <id> of <hypha>, said by the session <address> on this
machine, is listed`. One that leaves is `the to-do <id> of <hypha> left
the list: the session <address>, which said it, has it in this
machine's folder of to-dos no longer`. Each is one line, at level 6.

At most 512 such lines in a run of the daemon, and then one that says
no more are told. A to-do kept in the book through a start is not
listed again by it.

What it does not do:

- It brings no row back and keeps none away: his word and the to-do's
  own saying do that. It only names why.
- A to-do that stood as the daemon first kept a book, or as it starts
  with a book it can't read, bears no `rose` until it next rises.
- A far to-do he put off, whose put-off no surface gives anew after a
  start, stands under now with no `rose` until its ask moves or it is
  raised again: the daemon can't tell that from a row that stood.
- The book is believed whatever its age: after a spell unwritable, or
  a switch back to a generation from before the book and forward
  again, each to-do that came meanwhile rises `new` at the start, and
  a rising noticed since the file's last write is unspent again.
  Removing the file first makes every row stand quiet.
- Two to-dos of one session alike in when they were raised and what
  they ask, one leaving as the other is first told, are one renamed to
  it. A session that goes by no address has none read as renamed.
- A to-do that is listed and leaves between two tellings is never
  said, and a file of the folder's that can't be read for one telling
  has each of its to-dos said to leave and to be listed again.

## Retries

His done on a to-do a session on another machine said is handed to that
session by asking the node to steer it by its address, with an answer of
`done` to the to-do at the saying he answered ([`src/sends.rs`][sends],
[`src/owed.rs`][owed]). The node puts it in the session's inbox through
the link to its machine or refuses, and keeps none it couldn't put, so
the daemon sends again by itself:

- First, at once as he gives the done; once reached, the node has 35 s
  in all to be asked and to answer, however its answer's bytes come,
  past the 30 s it gives a far machine to take a steer.
- One at a time: each is answered, or given up on at 35 s, before the
  next is sent, so a session owed several is sent them one after
  another and never together, and one slow answer holds back the rest,
  those never sent going before those refused.
- After a refusal, 5 s on, then twice as long each time, 300 s at most.
- At once when the node says that session again, which it does only
  over a link that carries, though never within 5 s of the last send.
  That hurries one send: where it is refused too, the wait after it
  runs whole, so a session said over and over is not sent to every 5 s.
- Still unsent 60 s after he gave it, weighed after each send, the
  to-do's record reads as waiting again and bears `owed`, which the
  launcher reads as his done kept: its row stays away. A done asked
  there sends it at once and counts anew.
- At most 64 wait to be handed over. One more, given or borne on to
  a saying, lets go the one given longest ago: his done on it is
  forgotten and its to-do waits again.
  Where a done on the folder's is among them, the longest owed of
  those goes instead and stays done
  ([His Done on the Folder's](#his-done-on-the-folders)).

The sending ends once it is handed over, from when its session's word
on it is awaited ([Taken or Turned Back](#taken-or-turned-back)), once
he puts the to-do off, once that session
says that saying of the to-do no longer or words it otherwise (one said
again asking the same is sent the done for that saying,
[A Done Stands Through a Saying](#a-done-stands-through-a-saying)), or, where
no file is given to keep it in (`--far`), as the daemon starts again.
One that ends by what its
session says is his word no longer, and the journal is told: where its
session says that to-do again, its row waits on him. While its session
has ended a done rests: it is sent nowhere and stays his word. Once that
session runs again under the saying he answered, or another session
says that saying as its own or has the to-do's hypha loaded (a running
session before a parked one, by the address it goes by, and only one
whose presence says `toDosHeld`), it is sent
anew, its waits counted from then, and where it is sent
follows the hypha to the session that has it loaded next. Once an hour,
and as the daemon starts, the journal is told how many rest, each by
its to-do's key, the session it was given for and how long ago he gave
it, the first six named, and how many rest for a session that has not
ended, which is a warning where it is not 0. One whose own session runs
again is sent as before,
its waits and its 60 s counted from when he gave it, so a session that
ends and runs over and over is sent to no oftener than one the node
says again. The journal is also told of the first send of a done that
is refused, of one handed over after a refusal, and of one let go to
keep to the 64.

What it does not do:

- A send the node never answered may have been put, and is sent again:
  the node may first wait on a rested link, past the 35 s it is given.
- A done let go while its send is under way may still reach its
  session, though it is his word no longer.
- A put-off given while its done is being sent doesn't call that send
  back.
- A done on a to-do whose session has ended is sent nowhere until that
  session runs again or another has its hypha loaded, never to one
  whose presence says no `toDosHeld`, and never where
  its own then says the to-do anew asking otherwise or words it
  otherwise, which ends it as it ends any.
- A session that says another's hypha as the one it has loaded is sent
  his done on that hypha's to-do: its harness tells it of a to-do it
  doesn't hold, and nothing is settled there.
- A done passed to a session whose machine is out of reach is owed it
  on, with no end: the to-do's session has ended, so its row stays
  away, and its record says `owed` once it is a minute unsent. It
  reads as owed and not resting in far.json, by the line above, and is
  in neither hourly count.
- A node that is up and takes no asker is waited on with no end: the
  35 s run from when it is reached.
- The session's harness takes the answer only for a to-do it owns at
  that saying. A session that says another's address has his done put
  in that other's inbox, where it changes nothing unless that other owns
  a to-do of the key at that count.

## A Done Stands Through a Saying

A done of his is not undone by a raising alone (DM2UB0, 2026-12-18).
His done is given on one saying of a far to-do, and a later saying of
it brought its row back whatever had become of the done: a session
that never heard it had only to say its to-do again. So while no
session is known to have taken his done, a to-do said again asking the
same of him stays done ([`src/acts/borne.rs`][borne]): the done is his
word on the saying said now and is sent anew for it, and the journal
is told one line of it, which opens `the done given on "<hypha>:<id>"`
and says that it `stands though` a session says that to-do.

- Not known taken: still owed, resting, or handed over with no word
  of its session's yet. One handed over is borne on only while the
  to-do says it waits since when it did as he answered (`raisedAt`,
  which a to-do keeps while it stands in its session's list): one
  that left the list and was raised again waits on him, since its
  session may have taken his done in between.
- Asking the same: its title, its steps, the time it is for, its
  deadline and how it is known done. Why it waits, how long it takes
  and whether it is ready may read otherwise. One that asks otherwise
  waits on him again, his done ended as before.
- By whom: the session that said it, under another count; or another
  session that says the to-do next, which is then sent the done by its
  own address, unless a word of his already stands on that session's
  to-do or it gives no address and name.
- A done borne on never brings its row back, however long it is
  unsent: he pressed nothing for that saying, so nothing of it comes
  back to him for being untold. Its record bears `owed` once it is a
  minute unsent, as any done's does, with the to-do still `done`, so a
  done that reached no session is never read as plain done. It is sent
  on with the waits any done has.
- One its session took, or that was handed over before a send bore an
  id, is not borne on: said again after that, the to-do is a new ask
  and its row waits on him.

What it does not do:

- A to-do of the folder's whose session nobody can tell is unchanged:
  marked done, it waits on him again once its `raisedAt` is another
  ([His Done on the Folder's](#his-done-on-the-folders)).
- A done its session turned back stands turned back, also where it
  was turned back for crossing the saying said now on its way and that
  word was heard before the saying.
- When a to-do was raised is not kept through a start of the daemon,
  so a done handed over before the start is not borne on after it.
- The row that returns says nothing of why.

## His Done on the Folder's

His done on a to-do of this machine's folder is kept in
`mission/settled.json`, which no harness reads: the session that said
the to-do never heard it, went on waiting, and where it raised the
to-do again the row came back for a thing he had done. So that done is
owed the session that says the to-do, and stands through a raising
until a session took it (DM2UB0, 2026-12-18: the two together, never
the second without the first; [`src/acts/home.rs`][home]).

- Sent as a far one's is ([Retries](#retries)): the node is asked to
  steer the session by its address with his answer to the saying it
  says now, again while refused; it rests while that session has
  ended, with its row done, and goes to the session that has the
  to-do's hypha loaded once one does, or to one that says the to-do
  in the folder as its own under the count he answered, the file
  moved to that session's raising first.
- Only to a session the node says has the to-do's hypha loaded
  ([`src/far/holds.rs`][holds]). A session takes a done only on a
  to-do of the hypha it has loaded, and the folder keeps a to-do
  under the session that raised it whatever that session has loaded
  since: sent to one that runs with another hypha loaded, his done
  would be turned back and leave the file, undone by nothing he did.
  While its session runs without the hypha the file keeps the done,
  its row done and its record bearing none of the marks below, and
  the done is owed as the node next says that session has the hypha
  loaded, which has the to-dos told again. The journal is told of
  the first such in a run, in a line that opens `the done given on
  "<hypha>:<id>" is not sent to the session`.
- For a to-do of its own kind alone: a done on the folder's is borne
  on, inherited and passed on only for a session that says the to-do
  in the folder, and a far one's only for a session elsewhere. Where
  a key changes hands between the two, the done ends unsent, the
  file is left as it is and the other's row waits.
- Owed by what the to-dos tell, never by the act: each to-do of the
  folder's told done by his word, whose session gives an address and
  a name and has its hypha loaded or has ended, is owed that done
  for the saying it says now unless one is owed it already. So a
  done given before the daemon started, or before it told any
  session one, is owed as its to-do is next told.
  One worded otherwise under the same count, asking the same, stays
  owed as it was.
- While no session is known to have taken it, the to-do said again
  asking the same stays done, as a far one does
  ([A Done Stands Through a Saying](#a-done-stands-through-a-saying)):
  the file is moved to the raising said now before his word is read,
  so the daemon's record never says it waits, the done is sent for
  that saying, and the journal is told the same `stands though`
  line. A done still owed is borne on so through a raising at
  another time under the count he answered too, as a session that
  numbers no saying raises one.
- Its record says where the done stands as a far one's does, its row
  done through each: `owed` a minute unsent, `resting` while its
  session has ended and no session has its hypha loaded, `awaiting`
  once handed over with no word of its session's yet. History reads
  them from the record, and leads the done's row with where it
  stands, as a far one's does.
- One its session turns back leaves the file, so its row stands again
  with `turnedBack`, and a done there sends it anew. One turned back
  by a session the node says has the to-do's hypha loaded no longer
  is no word of that session's on his done: the file keeps it, its
  row stays done, the journal is told, and it is owed anew once a
  session it can be told to has the hypha loaded.
- The file is changed by one of the daemon's threads at a time, from
  its read to its rename ([`src/settle.rs`][settle]), so a done moved
  or dropped here never writes over his act given at that moment.
- One the file holds no longer, or holds as given at another moment,
  is sent no more. One still owed whose to-do left the folder is told
  the journal, in a line that opens `the done given on "<hypha>:<id>"
  is sent to the session` and ends on what stands in the file.
- Where nobody can be told, the daemon following no node, the
  to-do's session giving no address and name, or that session
  running without the to-do's hypha loaded as the node says it,
  nothing changes: a new raising brings the row back, and its
  record's `joel` says `untold` beside `anew`. A done that stood
  there would hide a session saying again what it can't know he did.

What it does not do:

- For You reads a to-do of the folder's from its record wherever the
  daemon has told one: its list from `state`, his word from `joel`,
  and a row back `untold` or turned back as the record says it, so a
  raising the node tells first shows no row while the record says
  done. One the daemon has told no record of, and every one while
  the daemon has yet to answer, it weighs itself from the node's
  telling of the folder and its own read of the file, and there the
  row shows and may ring for the moment until the file is read
  again. Its bell is still its own memory of what it rang for:
  `rose` is read only for `untold`, and no `noticed` is asked for a
  folder's key.
- A session whose presence names no to-dos it holds, as a harness
  from before it took a done names none, is never said to have a
  hypha loaded, so it is told nothing and its row comes back on a
  raising, `untold`. Of two sessions that say one hypha loaded, the
  one the node's records put first is the one told.
- `untold` is weighed as the row is told, by who can be told then: a
  session that took his done, left the hypha, came back to it and
  raised the to-do anew before the node said so has that return say
  `untold` though it was told.
- A session that leaves the hypha as a done reaches it turns the done
  back before the node says it left: read as that session's word, the
  done leaves the file and the row stands again.
- The mark of a done turned back on a to-do of the folder's is kept in
  memory alone, where a far one's is kept beside its to-do: a start of
  the daemon drops it, and the row then waits with nothing on its
  record saying his done was turned back. The journal's line from
  before the start is what is left of it.
- What a session took is not kept through a start of the daemon, nor
  through a telling its to-do is missing from, as where its file is
  read while it is replaced: each done that stands on a to-do still
  listed is sent once more after either. A session that took a done
  lists the to-do no longer, so one sent so is one no session took,
  but for a send under way as the to-do went missing, which is then
  sent twice: a harness tells its session of the second in words and
  turns nothing back.
- No more are owed at once than the sender holds, 64, and of the
  folder's no more than 32 are laid to rest for sessions that had
  ended, so those leave room for a done owed a session that runs;
  one owed a session that ends after rests beyond that, as a far
  one does. A done past either is owed at a later telling, the
  journal told of the first in a run with which of the two kept it;
  raised again before then, its row is back with nothing saying why.
  A far done given or borne on while the sender is full lets the
  folder's longest owed go, which the journal is told: it stays
  done, and is owed again once fewer wait. A folder's own borne on
  then is owed once fewer wait too, the file moved all the same.
- One handed over, with no word of its session's yet, whose to-do is
  raised at another time waits on him again. Where that raising
  bears the count he answered, the send still awaits its session's
  word, and turned back then the done leaves the file as any turned
  back does; under another count the word is awaited no longer, and
  the file keeps the done.
- A file that refuses a move or a drop is told the journal once a
  run, with why: the row then waits again where a move was refused,
  and stays done, with nothing sending that done again, where a drop
  was.
- A writer of the file outside the daemon is not held off: his word
  written there between the daemon's read and its rename is lost, as
  it was for an act.

## Taken or Turned Back

The node says a done was put the moment its steer is written, before
its session reads it, so a done handed over is not yet taken (DM2UB0,
2026-12-17). Each send names a talk by an id of its own,
`answer-<ms>-<n>` with `n` counted from a million, the shape the
launcher mints for an answer to an ask, and the session's harness
writes how it went as lines of that talk's record, which the node
carries home and the daemon follows ([`src/acts/turned.rs`][turned]):

- Taken, where a line says `delivered` or `replied`: the journal is
  told, and the done stays his word.
- Turned back, where a line says `failed`, with that session's `why`:
  while the to-do is still the one he answered, his done is his word no
  longer, the to-do waits on him again, and its record says so
  (`turnedBack`). A done there is sent anew under a new id. The journal
  is told that it was turned back, how often, and how long the why is,
  never the why's letters.
- Neither yet: the done awaits, with no clock. A session heard and
  silent is never read as a no. The to-do's record says so while it
  does, `awaiting: {"since": …}` with when he gave it, beside the
  `owed` one bears whose done hasn't reached its session: its row
  stays away, and the launcher's History says of his done which it is
  (DM2UB0, 2026-12-18). A done still owed, or given on a saying its
  session has since raised anew, bears none.

The mark leaves with the to-do, once its session raises it anew, or
once it asks something else of him (its title, steps, time or deadline,
or how it is known done); a why reworded keeps it. Once an hour, and as
the daemon starts, the journal is told how many dones are handed to a
session that has said nothing of them, each by its to-do's key, the
session and how long ago he gave it, a warning where it is not 0, and
how many to-dos stand turned back, each with how often.

Nothing here rings: the record's `turnedBack.at`, newly there, is the
one thing a bell would read.

What it does not do:

- A done sent before the daemon kept ids bears none, and stands as it
  did: handed over, it is taken as reached.
- A session's word is read only while the node holds its talk, a day
  after the last line written there. One said after is never heard, and
  its done awaits on.
- A node that lays no mark of the person on the steer has the session
  turn the done back as one it can't tell is his: where the link to
  that machine is unproven, where the far node gives no answer in 2 s,
  or where it restarted before the session asked it.
- A done turned back for a to-do its session says no longer, or says
  in other words by then, brings nothing back: the journal alone is
  told.
- His done's record is one of the three newest answers the agents
  daemon serves of that session, so three dones sent to one session
  put an older answer to an ask of its out of the launcher's sight.
- Nothing tells him of a done that awaits but the hourly count.

[daemons]: ../../docs/daemons.md
[turned]: src/acts/turned.rs
[borne]: src/acts/borne.rs
[holds]: src/far/holds.rs
[home]: src/acts/home.rs
[owing]: src/acts/owing.rs
[main]: src/main.rs
[stream]: src/stream.rs
[interface]: src/interface.rs
[afar]: ../quickshell/WaitingAfar.js
[far]: src/far.rs
[kept]: src/far/kept.rs
[stands]: src/far/kept/stands.rs
[acts]: src/acts.rs
[settle]: src/settle.rs
[back]: src/acts/back.rs
[clear]: src/acts/clear.rs
[owner]: src/acts/owner.rs
[tells]: src/tells.rs
[sends]: src/sends.rs
[owed]: src/owed.rs
[laid]: src/laid.rs
[rose]: src/rose.rs
[start]: src/rose/start.rs
[untold]: src/rose/untold.rs
[left]: src/history/left.rs
