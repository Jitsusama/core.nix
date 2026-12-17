# What an Ostiole Answers

An ostiole window draws a session for Joel. Other programs of his account
ask it three things: which windows are open and what each shows; to show
a cell in one he already has open, as his launcher does on his own
Return; and to say on that window's row what came of such a press.
This page is what both sides hold to. The examples beside it
(`asks.jsonl`) are each an ask and what it is answered; a window's cases
answer them and a client's stand-in answers from them, so neither side
tests against its own reading of the other. How a line of them reads is
said under [The Examples](#the-examples), and `tests/contract.rs` holds
the file to this page.

A window speaks the house's daemon interface, version 1
([`docs/daemons.md`][daemons]), through [daemon-serve][serve], so the
shell's client and daemon-client ask it as they ask any daemon and
nothing here is a dialect. No site's feed is declared on these records:
a feed is read by any process and any page of the machine, and these are
the account's alone. What this page adds is one kind, two asks and their
refusals.

## What Stands

All of this is served, and what a part still owes is said where the
part is.

- Served: the line door (below), and the two files beside it. It holds
  no session's ask out, and won't until it reads who asked as a window's
  socket does.
- Served: the one address, `ostioles`: its records, its watch and its
  health, and `show` and `say`, each of which it refuses
  `not-the-persons` to a session's own ask as a window does, and else
  passes on to a window.
- Served: a window's own socket and its record.
- Served: `show` there, refused `not-the-persons` to a session's own
  ask: the window reads who asked (Who May Ask, which says what that
  keeps out and what it doesn't).
- Served: `say` there, one line on the window's row, held to whom `show`
  is held. The one address passes it on to the window its caller names,
  which is the one that caller raised.

## A Window's Socket

Each window that runs keeps a socket in the login's runtime folder,
`portal/windows/PID`, the name its own process id. The folder is the
account's alone (0700) and so is the socket (0600). What lay at the name,
left by a process of that number that was killed, is taken away before it
is made, and the socket goes as the window ends by itself.

No caller is heard until the window takes shows: one that comes sooner
waits, and is answered as any other is. As a window ends by itself it
holds no record, and each watch of it is sent that its key is gone. A
window may end before a watch has read that, and one that is killed
sends nothing. A watch whose connection ends has not been told its
window is gone either: a window that runs hangs up on a watch that stops
reading. It asks again at the window's socket: a window that runs
answers; one that takes no connection, or whose socket is another
process's by then, is gone; one that hangs up unanswered or says nothing
is taken to run on, and is to be asked again.

A window begun before the update that brought the socket keeps only its
line door until it begins again, and the one address neither lists it
nor asks it. Where it is the only window open the one address says
`no-window` of a window plainly open; where another is open, a show that
names no window turns that other one, though the older shows the cell
already. A caller that would reach the older window reads it at
`portal/open/PID` and asks its door. One that takes the one address's
word alone opens a second window beside it, as his launcher does. A
window begun before the
update that brought the refusal of a session's `show` still takes such a
show until it begins again. How many such windows an update leaves is
not measured.

`hello` answers the domain `ostiole-window`. The domain holds one kind,
`window`, and a window holds one record of it, its own:

| Field      | What it says                                              |
| ---------- | --------------------------------------------------------- |
| `key`      | `window:PID`                                              |
| `kind`     | `window`                                                  |
| `process`  | the window's process id, a number                         |
| `terminal` | its terminal's process id as the terminal says it, a number; null where it says none |
| `shows`    | the cell it shows: `address`, `session`, `name`, and `machine`, null where the window wasn't told one; the whole null only from when the window begins until the first thing it hears |
| `opening`  | the address of a cell it is opening and doesn't show yet, the one its portal was begun on where that reads as an address, until the first thing the window hears, else null |
| `typing`   | `window` while his keys are the window's, `cell` while they go to the cell |
| `focused`  | whether its terminal has the focus, as the terminal last said; a window begun in a terminal that never had it says true until it is focused and left once |
| `touched`  | when a key, press or paste of his last came there, in milliseconds since 1970, floored to the second; when it began, until one does |
| `buffers`  | the addresses in its buffer list, in the list's order      |
| `since`    | when the window began, in milliseconds since 1970          |

`buffers` is addresses alone. No field holds what a cell drew, what he
typed or what a buffer keeps, and none is added that would: a watcher
learns where a window is and which cells it lists, never what a cell
says.

`get`, `list` and `watch` answer that record as the interface says. A
watch is told when a field moves, and `touched` moves at most once a
second, so a window typed in tells a watcher one line a second and no
more.

## Show

```json
{"id": 7, "ask": "show", "address": "REEF02"}
{"id": 7, "shown": {"window": "window:4242", "terminal": 4100,
  "state": "shown"}}
```

The window does what `:e` of that address does and nothing more. It types
nothing, answers nothing and starts nothing, opens no window and takes no
focus: bringing its terminal forward is the caller's to do, by `terminal`,
which is null where the window's terminal says no process, and a caller
then has nothing to bring forward by.
The keys are the window's once the cell shows, whoever had them, so no key
he presses next goes to a cell a program chose. Its line says "asked from
outside" as it opens and "shown from outside" once it shows, and its
journal says which process asked. Where the cell comes as the window
turns from a session that ended, the line says which ended first and
"shown from outside" after it.

`state` is `shown` where the window shows the cell as it answers, which it
may have done already, and `opening` where it has begun to and the join
isn't made. Its record says so before the ask is answered, so a caller
that lists it next reads what it was just told, and its journal says the
same word of the ask in the field `PORTAL_ASKED_CAME`. A window that still
waits for that very cell to come to its node says `opening` too, and opens
it then; its record says that address as `opening` for as long as it
waits.
A window asked for a cell it is opening already says `opening` and asks
its node nothing anew, whoever began that open, and the open stays whose
it was: a cell his own key began to open comes as his, with no word of an
ask on its line. A window asked for the
cell it shows while it opens another that an ask began leaves that one
unopened: of two asks, the cell asked for last is the one shown. An open
no ask began goes on, his own key's and the window's turn from a session
that ended alike: the window says `shown` and opens that cell when it
comes. So does any open, an ask's too, while the session shown has ended
and that open is all that keeps the window; a cell asked for then that
can't be joined ends no window that has another buffer to turn to. An ask
is answered within five seconds or refused as `too-slow`. A `show` may be
the first line on its connection: no `hello` is owed before it.

An address is letters, figures, `-` and `_`, 64 at the most. A window
holds eight shows unanswered at once, whoever asked each, and refuses one
more `busy` at once. An ask the window lets go unheard, as one that is
ending does, or one that still waits for another cell than the ask
names, is refused `no-answer` at once, and never after five seconds as a
slow one is.

A refusal is the interface's error, a `code` and a `message`. Nothing is
moved by an ask that is refused, but one refused `too-slow`: the window
was passed it and said nothing, so it may have read it and the cell may
yet come up there. Where more than one refusal fits an ask, the first of
these is said: `not-the-persons`, so that a refused ask is told nothing
of what is open, though a read stays open to any program of his account
that reaches the folder; `bad-address`; `no-window`; `busy`; then what
the window asked finds of the cell, `no-cell` or `node-silent`, or
`no-answer` where it lets the ask go and `too-slow` where it says
nothing.

| Code              | When                                                  |
| ----------------- | ----------------------------------------------------- |
| `bad-address`     | the ask names no one address of at most 64 letters, figures, `-` and `_` |
| `bad-words`       | from `say` alone: its words are no one line a row takes (Say); nothing is said |
| `busy`            | the window holds eight shows unanswered already, or took six lines to say in the last minute, or the one address passes on sixteen shows, or sixteen lines: nothing is moved or said; a show is good again in a moment, and so is a line the one address refused, while a line the window refused is good once one it took is a minute old |
| `no-cell`         | the window's node holds no cell at the address         |
| `node-silent`     | its node isn't answering, and the window holds no cell at the address; or it holds one and can no longer ask its node |
| `no-answer`       | the window let the ask go unheard, as one that is ending or still waits for another cell does: nothing is moved |
| `too-slow`        | the window said nothing in five seconds: no word on the cell, which may yet come up there, or on the line, which may yet be said |
| `not-the-persons` | the ask isn't a press of his own (below)               |
| `no-window`       | from the one address alone: no window is open, or the one named isn't, or a line to say named none |

## Say

```json
{"id": 8, "ask": "say", "words": "Reopen brought no cell: its pi ended"}
{"id": 8, "said": {"window": "window:4242"}}
```

The window says the words on its row, after the mark "said from outside",
as a note like any other: it stands until the row's next thing or his
next key, and `:messages` reads it back. Nothing else moves: no key,
cell, buffer, cursor, focus or terminal. It is for what came of a press
of his made somewhere else, said where he then looks: a caller that
raised this window and brought it no cell says why here. A row too
narrow for both sheds the words and keeps the mark, so no line a program
wrote reads as the window's own.

`words` is one line of 1 to 80 characters, and nothing in it is cut or
mended: letters and figures of any script, the plain space, the
punctuation a keyboard has and `« » ‘ ’ “ ” – — … ·`, with no
space first or last. Anything else refuses the line whole as `bad-words`: every
control, every character that turns a line about, hides or joins, every
other space and separator, a picture, and a mark sent apart from its
letter, so a caller sends each letter as one character. A window takes
six lines in any minute, counted apart from the shows it holds, and
refuses one more `busy` at once. A line the window lets go unheard, as
one that is ending does, is refused `no-answer` at once; one it says
nothing of in five seconds is `too-slow`, and may yet be said. `said` is
answered once the line is on the row, and names the window that says it.
An ostiole that still waits for its cell has no row: it says the line,
after the same mark, where it says what it waits for, and answers `said`
as well.
A `say` may be the first line on its connection, as a `show` may.

Its refusals are `show`'s, by the codes above and in this order:
`not-the-persons`; `bad-words`; `busy`; then `no-answer` or `too-slow`.
A window begun before the update that brought `say` answers it
`unknown-ask`, the interface's own refusal: it has no row to say on by
this ask, and its caller says its word to the desktop's notices.

## Who May Ask

Any program of his account that reaches the folder may read: `hello`,
`get`, `list`, `watch` and `health`. The folder's mode is all that holds
another account out. A command a fenced pi session runs is shown neither
that folder nor the daemons'.

`show` is his own press and nothing else's, since which cell a window of
his shows is his to choose. The window reads who asked from the socket,
never from the ask, and refuses `not-the-persons` where the asking
process carries `PI_BASH_CALL`, `SUBAGENT_SUPERVISOR` or
`SUBAGENT_RUN_ID`, where what it carries can't be read, and where a
process it descends from carries one, for as far up as they are his
account's and can be read. A show that comes by the one address is judged
there, and then by the window, which reads the daemon as it reads any
asker: the daemon carries none of these as the login starts it. One a
session's command started carries one, and every show it passes on is
then refused at the window, in words that speak of where the daemon was
started. A caller waits for its answer: one that says its show and ends
at once is shown where the window read who asked in time, and refused
`not-the-persons` where it did not. A window on a Mac reads no asker,
and refuses every `show` at its socket `not-the-persons`, his own press
and the daemon's ask among them. `say` is held to whom `show` is held, by
the same reading and the same code, in words that open on the line.
Nothing proves a caller that carries none is his launcher. The marks keep
out a session's own ask and no more: a program of his account that
descends from no session can still move which cell a window shows and
say a line on its row, which is all it can do here, and a session's
unfenced command can start one through the login's service manager.

A show the window refuses for who asked it is said in the window's
journal, with the process that asked, the cell it named and why. Its
field `PORTAL_ASKED` holds the address, and is empty where the ask named
no cell as a cell is named. Each reason is said once a minute at most,
and the next line of it ends with how many like it went unsaid since the
last. A caller the window hangs up on, and a show refused `busy`, are
each said there at that pace too. A window that ends with some still
unsaid says how many, once, unless it is killed; its field
`PORTAL_ASKED_UNSAID` holds the count. A line to say that is refused for
who asked it or for its words, or turned away `busy`, is said there too,
each once a minute at most, with the process that asked and why and
never its words, which a refused asker chose; one the window lets go
unheard is said nowhere: its fields are `PORTAL_SAY_BY` and
`PORTAL_SAY_CAME`, so no reader of the shows asked meets one among them.
A window whose own process
carries one of those names says so in its journal once, as its socket is
first served: if he began that window, his login's environment holds a
session's names, and every show asked from that login is refused, his
own press too, until what asks is begun from a login without them.

## The One Address

A client that would rather not find each window asks one daemon,
`ostioles`, at `daemons/ostioles.sock`, which keeps the six points
[`docs/daemons.md`][daemons] asks of a daemon. It follows every window's
socket and serves the same `window` records under the same keys, so a
watch there is told as windows open, move and close. It lists them in
the order a show that names no window tries them: the one of greatest
`touched` first; where two tie, the one `focused`, then the one that
began later. Its health names one source, `windows`.

It takes `show` with one field more, `window`, a key:

```json
{"id": 9, "ask": "show", "address": "REEF02", "window": "window:4242"}
```

Named a window, it asks that one alone. Named none, it asks a window that
shows the address or is opening it, else the one of greatest `touched`;
where two tie, the one `focused`, then the one that began later. It asks
the window `show` and the address on a connection of its own and says
back what the window answered, whole, under the asker's `id`. A window
it can't connect to, one whose socket another process listens on, one
that hangs up with no answer and has ended, and one that answers
`no-answer`, having moved nothing, are each passed over for the next; a
`no-answer` is said back, the first window's, only where no other
window took the show. One that is passed the ask and says nothing, or hangs
up and runs on, is `too-slow`, and no other is tried, since the cell
may yet come up in that one. Which of the two a window that hung up
is, the daemon asks it: a `hello` on a connection of its own, which a
window that runs answers. One whose socket is gone or refuses that
connection, that hangs up on the `hello`, or that is another process's
by then has ended, which the daemon's journal says; one that takes no
connection or says nothing in what is left of the wait is taken to run
on, and so is one the daemon couldn't ask. One that takes no
connection, or not the ask, in time is `too-slow` as well, with nothing
shown. The daemon waits six seconds in all, however many windows it
tries.

What a window answers ends the ask, a refusal as much as a show, but
`no-answer`: `no-cell` from the one asked is said back though a window
on another node might hold the cell, since one ask has one answer. A
caller that knows which window it means names it. One that names none
takes the daemon's choice, and a window a session began can win that,
since a window just begun was touched last: so a caller with a screen
of its own, which knows the window he pressed in, names that window.

Four codes are the daemon's own to say: `no-window`, at once, where
none is open or the one named isn't, and it opens none, opening a
window being the caller's; `bad-address` where the ask says no one
address of at most 64 letters; `busy`, at once and with no window
asked, where it passes on sixteen shows already, whoever asked them;
and `too-slow`. It counts a show among the sixteen before it tries any
window, so where each window it lists has gone one past sixteen is
told `busy` and not `no-window`. It checks its own caller as a window
does before it asks any.

It takes `say` with the same field, which a line must name:

```json
{"id": 10, "ask": "say", "window": "window:4242", "words": "Reopen brought no cell"}
```

It chooses no window for a line, since a line is about one window, the
one its caller raised: said in another it would tell him of a press he
made elsewhere. A line that names none, or a window the daemon doesn't
list, is refused `no-window` at once, and so is one whose window's
socket has gone or is another process's by then. A window just started
is listed once the daemon has heard its first record, so a caller names
a key it read from the daemon, in a show's answer or a list, and a line
for one not yet there is asked again once it is. The daemon checks its
own caller first, as it does for a `show`, and refuses a session's
`not-the-persons` in the words a window says of a line. It reads
nothing of `words`: it asks the window `say` and the words as they were
asked, on a connection of its own, and says back what the window
answered, whole, under the asker's `id`, a `no-answer` too, since a line
has no next window to try. So `bad-words` is the window's to say, and
comes after `no-window` here. A window that is passed the line and says
nothing in the daemon's six seconds, or hangs up with no answer, is
`too-slow`, and the line may yet be said; the daemon doesn't ask
whether that window runs, there being no other to try. One that takes
no connection, or not the ask, in time is `too-slow` as well, with
nothing said. The daemon passes on sixteen lines at once, counted apart
from the sixteen shows, and refuses one more `busy` at once with no
window asked; how many lines a window takes in a minute is the window's
to refuse. Its journal says who asked a line, for which window where
the ask named one by its key, and how it was answered, and never the
words.

A window whose socket stands and that answers no watch through thirty
seconds of being asked is followed no longer, until its socket is made
again or the daemon starts again: it is listed no more, and no show
reaches it here. One that answered and then has nothing to say is
waited on for as long as it runs.

A socket in the windows' folder is a window's only where the process
that listens on it is the one it is named for, which the daemon reads
from the kernel as it connects: one another process listens on is
followed no further. That holds a name to its maker and no more: a
process that listens under its own number, hands the socket to another
and ends has left a name that still passes for as long as the other
holds it. A record is held only where its `process` is that number
too; its `terminal` is held to nothing. Any
program of his account can still lay a socket under its own number and
say what it likes there, the order it is listed in included, so the
page says who may ask and not yet who may be a window.

## The Line Door

The door from before this interface stays, for callers built on it. It is
a socket, `portal/door/PID`, in a folder beside the windows', the
account's alone as theirs is. A caller says one line, `show ADDRESS`, and
is answered one:

- `shown`
- `refused:`, a space and why, where the window wouldn't show the cell:
  its node holds none there, isn't answering, or can no longer be asked
- `unanswered:`, a space and why, where the window said nothing in five
  seconds, or let the ask go unheard as one that is ending or still
  waits for another cell does, which the door says at once

An address is 64 letters at the most; a longer one is refused as a line
that asks nothing the door takes, and no window hears of it.

An ostiole started before its cell is there waits for it with this door
and its socket open, and answers each show asked at either as it hears
it, keeping none. A show of the very address it waits for is told
`opening`, `shown` at this door, however long the wait and whether or not
the cell ever comes. Any other is let go unheard at once, so its caller
asks another window or opens one: a show of another cell, any show asked
of an ostiole that waits for whichever session comes first, and any asked
of one started on a cell's name and not its address. Each is answered as
it is asked, whatever its node does: one that isn't answering, or that
takes a connection and says nothing, holds no caller. The wait lasts until
its window runs, so a show asked while the ostiole asks its node how the
cell that came is joined is answered the same way. Each show it answers
so it says in the login's journal, with the process that asked, the cell
and what its caller heard: one a minute of those told `opening` and one a
minute of those let go, a later one saying how many like it went unsaid
before it, and the wait's end how many it never came to say, its count
in `PORTAL_WAITED_UNSAID`. An ostiole begun on what
reads as an address, one plain word of 64 letters at the most, waiting or
not, says it in its record as `opening`, in capitals, from before any
caller is heard, so a caller that picks a window by its record picks this
one for that cell. One begun on a name of one such word says that word too,
which is no cell's address unless a cell has it; one begun on any other
name, or on none, says null there.

`ostiole --to PID ADDRESS` asks it and ends 0 where the window shows the
cell or is opening it, 77 where it refused, 69 where no window answered at
that door or the one there didn't say, and 64 where the line names no one
address, of 64 letters at the most, or a pi session's command ran it. Its
words tell the two 69s apart: that no ostiole of that process answered,
or that the one there didn't say whether it shows the cell. A caller
takes any word it doesn't know as no answer, never as a refusal, so a
window that is busy is never taken for a cell that can't be shown.

Nothing at the door holds a session's ask out. It is `ostiole --to` that
refuses to ask for a pi session's command; the door reads who asked only
to journal it, so a session's unfenced command that writes the line
itself is shown. The rule of his press (below) is held at a window's
socket and at the one address, and not here.

Beside the door, `portal/open/PID` says that a window runs, in which
terminal and on which cell, and `portal/shows/NAME` which cell he is
looking at, only while its terminal has the focus; `src/stands.rs` and
`src/shows.rs` say each whole.

## Who May Signal In

Four kinds of thing come to a window from outside, and each has one
rule.

- A read: `hello`, `get`, `list`, `watch` and `health`, for any program
  of his account. It learns where a window is and which cells it lists,
  never what a cell says.
- His press, made somewhere else: `show` today. A key of his launcher,
  of his desktop or of any other thing he presses is his hand reaching
  the window, which does for it what a key of its own does and nothing
  more. Only a process that runs for no session may ask one, which a
  window's socket and the one address hold and the line door does not
  (above), and each is journalled with who asked. Every act a key of the
  window does that types nothing to a cell, answers nothing one asks and
  ends none is to be asked this way, by the name the key language gives
  it; `show` is the first.
- What came of that press, said where he looks: `say`. A program that
  made his press for him and raised a window may say one line on that
  window's row of what the press did, after a mark that says it came
  from outside. It is held to whom `show` is held; one said is
  journalled with who asked, and one refused as Who May Ask says.
- A session's word to him: never by this interface. What a session wants
  him to see it says to its node, as a look or an ask, and the window
  draws what its node holds; any other program that made no press of his
  says it to the desktop's notices. So a thing said has one home and he
  reads it in one place. No ask puts a page in a window, and this page
  adds none.

## The Examples

Each line of `asks.jsonl` is one exchange: whom it is with (`of`, which
is `window`, `ostioles` or `door`), what it shows (`case`, said once for
each `of`), the `ask` and the `answer`, and under `then` what a watch is
told after. Two more keys say what decides an answer where the ask
doesn't:

- `given`: the windows open, by key; empty is none open. Each is as the
  file's answers show its record, and they show it one way throughout.
  What a watch is told under `then` is how it moved after, and no part
  of that.
- `when`: what else is so.

| `when`            | What is so                                            |
| ----------------- | ----------------------------------------------------- |
| `no-cell`         | the window's node holds no cell at the address         |
| `node-silent`     | the window's node isn't answering                      |
| `window-slow`     | the window is passed the ask and says nothing in time  |
| `window-unheard`  | the window lets the ask go unheard                     |
| `window-busy`     | the window holds as many shows as it takes at once, or took as many lines as it takes in a minute |
| `asker-a-session` | the asking process carries a pi session's mark         |

A line with no `when` is asked by a program that runs for no session, of
windows that answer at once, on a node that answers and holds a cell at
the address asked.

What binds in an answer is its shape and the names of its fields, the
`domain`, the `kind`, a refusal's `code`, the `state`, and which of the
given windows `window` and `terminal` are. The numbers, addresses, names
and times are made up. A refusal's `message` is for a person to read: a
client matches on no word of it, and it runs to 240 characters at the
most where a window or the one address words it. The interface's own
`unknown-ask` and `unknown-kind` are held to no such bound: each says
back whole the name it doesn't know, however long, and cutting that is
daemon-serve's, owed there. A replay that meets an `of`, a key or a
`when` it doesn't know fails, rather than pass a case it didn't run.

## Left Out, and Why

- Nothing here types to a cell, answers what one asks or steers one:
  those are the node's, asked of the node.
- Nothing here opens a window. A caller that finds none runs `ostiole`
  with the address.
- Nothing here opens what a look points at where he is, yet. It is his
  press, and comes as an ask of the second kind.

[daemons]: ../../../docs/daemons.md
[serve]: ../../daemon-serve/src/lib.rs
