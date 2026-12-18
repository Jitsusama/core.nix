"""Stand in for the node, for a check that opens the portal in a real terminal.

    node-standing-in.py SOCKET COMMAND...

Listens on SOCKET and answers what the portal asks a node, a line of JSON for
each line asked: its hello, the watch of its cells, the watch of what Joel
said to cells from outside them, the get of a session by
its key, whose words to join are COMMAND, run as given, the list of its
sessions with since when each wants Joel, the list of them with how each
stands, which says ended one a steer closed and the one whose session
ended, and idle every other, the list of what its cells
murmured, a recall of what sessions wrote, which it answers for one cell as
a reader on another machine would, with the lines of that cell's that hold
the words asked and a count of older ones, and says every other session
unread, and the watch of a session by its
key, which is told a few seconds on that what the session does now has moved,
so a finder left open is seen to follow it. The cells are made up, one needing
Joel, for two and a half hours by whatever clock the check runs on, and some
stuck, so a portal given no name has the one cell to open, its line has counts
to say and its finder a wait. Each cell says it last took a turn so long
before this started, no two alike, so the finder has an order to lay them in
and each row how long ago to say; a cell is one that changed where a window
saw it before its turn, and the session of the one nobody has opened since spring has ended,
so it has nothing to join. A steer that closes a cell is answered as the node
answers one it handed on, and a moment later every watch of cells still open
is told that cell has gone, as a session that closed is no more among the
node's cells; the one whose session ended is refused, the node holding
nothing at its address. The cell that needs Joel points him at a page and
asks only that he see it, as a session's want says a look, and the list of
sessions with their lines says so until a steer answers that want, by the
name the harness gives it and as Joel, that he saw it: any other answer is
refused, and one taken closes no cell. A second session, which needs
nothing of him, lists in its presence alone a file in his home that it
points him at, as a session on his own machine does with no want raised,
and lists it until a steer answers, by that look's own id and the raising
its entry says, that he saw it. A third session, the one that runs on
another machine, lists in its presence a file there, with the copy of it
its quest's folder holds on every machine: the quest, the file's place in
that folder and the sum of its bytes; it lists it until a steer answers the
same way. A fourth lists in its presence a page that asks him to pick one
of two answers, said by their labels alone as a look's file says them, and
lists it until a steer answers, by that look's id and raising, with one of
those labels letter for letter: that he saw it is refused, as is any word
the look never offered. Each cell's record names the machine it runs on, the
node's own for every cell but that third session's, and the list of the
node's machines marks which is its own after the other, so a portal that
took the first listed would take every cell but one for a far one. The
session of the work the check starts
lists in its presence its own screen as a look, which nothing but its own
cell shows, and lists it until a steer says, by that look's id, that he
saw it. Every session works in a worktree but the
steward's, which works in a folder, and every one ran under no fence but
the launcher's, which ran strict. The stand-in for the desktop's shell
(shell-standing-in.py) says here which sessions it brought back and the
fence it started each under, by an ask no node has, as nothing in a check
starts a session again: a moment later each that came back under the fence
it ran under is among the cells once more, and every watch of cells still
open is told so, as a session started again registers. The stand-in for
the node's command (mycelium-standing-in.py) says here what new work it was
asked to start, by another ask no node has, and is answered the machine and
the hold its session runs under: a moment later a cell named by that work
is among the cells, every watch of cells still open is told so, and the
list of sessions cut to each one's hold and machine names its session by
that hold, as a session just started registers. One work is answered
otherwise, by its words: it isn't answered until the walk says, by an ask
no node has, that it starts, and no cell of it is held until the walk says
by another that its cell has come, so the walk reads what the portal says
of work on its way and of a cell started that isn't here; by a third the
walk says that cell has gone, and it is held no more. Once a file is there beside SOCKET, named as
it is but ending .answered, Joel has answered that cell and none needs him,
so a portal given no name has only where he was to go by. The walk says
here, by two more asks no node has, that the machine has just booted, from
when a watch of cells is answered the receptors alone, as a node holds no
session's cell until it has begun one again, and then that the sessions are
begun: every watch of cells still open is told each cell, all at once,
which a node that begins them one at a time isn't held to. By one more
such ask it says that the cell that needs him wants its page seen again,
as a session raises a want anew once he has answered it. A line that is
the node's own `Sprout`, which the window writes on the socket where no
agents daemon is there to ask, is answered as a node answers one, by what
the stand-in for the node's command answers the same work asked in that
command's words, so one program holds what becomes of each work; one that
doesn't say the window asks is refused, and nothing starts. It serves until
it's ended. Long because it is the one node of one walk, whose every answer
is read against the cells, sessions and looks the others are made from.
"""

import contextlib
import datetime as dt
import hashlib
import json
import socket
import subprocess
import sys
import threading
from pathlib import Path

# How the node says a cell stands that needs Joel.
NEEDS = "needs-you"
# The quests the cells work on, by id: the one that needs Joel and one more
# on the first, three on the second, two on the third.
BUILDS = "QEST-20261203-BLD7HR"
ROOMS = "QEST-20261204-RM5LNK"
FINDS = "QEST-20261205-LNCH3R"
# Each cell's address, its name, how it stands in the node's words and the
# quest it works on, the last cell on none. Only one needs Joel, so which a
# portal given no name opens rests on no order.
CELLS = [
    ("GATE01", "Gate on a Room, Run in the Sandbox It Builds", "moving", ROOMS),
    ("MIRROR", "The Mirror Builds Every Hour", NEEDS, BUILDS),
    ("ROOMS1", "Rooms Link to Rooms", "moving", ROOMS),
    ("KEYS02", "Keys for Rooms, Cut by the Node", "stuck", ROOMS),
    ("DRAWER", "A Drawer Draws in Time While Joel Types", "stuck", BUILDS),
    ("LAUNCH", "The Launcher Finds a Cell by Its Name", "moving", FINDS),
    ("STEWRD", "The Steward Keeps What Waits on Joel", "quiet", FINDS),
    ("OLDONE", "An Old Room Nobody Has Opened Since Spring", "dormant", ""),
]
# The machine the receptors run on, and each receptor's source, how it
# stands in the node's words, what it brought in this hour and today, how
# much of today's is to Joel and how many units cells want of it. The node
# keeps each among its cells, named by its source and its machine.
MACHINE = "kestrel"
# The machine the one session that runs elsewhere runs on, which its cell's
# record names.
AFAR = "wren"
RECEPTORS = [
    ("slack", "reading", 2, 12, 3, 4),
    ("mail", "failing", 0, 5, 1, 1),
    ("calls", "quiet", 0, 0, 0, 0),
]
# What Joel said to cells through the node: the cell it went to, his words,
# how many minutes ago by whatever clock the check runs on, the marks the
# node's record has of what became of it, and why where it failed.
LINKS = (
    "Link the rooms two at a time, and say which pair you start with before "
    "you cut anything, since one of them may still be occupied"
)
SAID = [
    ("ROOMS1", LINKS, 4, ["taken_up"], ""),
    ("KEYS02", "Cut the keys again", 40, ["failed"], "the turn ended with no answer"),
    ("MIRROR", "Run it in the sandbox", 180, ["taken_up", "answered"], ""),
]
# How many minutes before this node started each cell last took a turn: no
# two alike, and in no order their names or their standings would give, so
# the finder lists those that don't need Joel by their turns, the newest
# first, each row saying how long ago. Those told in hours and days are
# midway between two of the words a row says them in, so their rows read
# the same for as long as a check runs, "1 h", "5 h", "1 d", "9 d"; the
# three told in minutes count up as it runs. Every one is after what the
# check says a window showed, so a cell one showed has changed.
TURNS = {
    "GATE01": 3,
    "ROOMS1": 12,
    "KEYS02": 45,
    "LAUNCH": 90,
    "MIRROR": 151,
    "DRAWER": 330,
    "STEWRD": 26 * 60,
    "OLDONE": 9 * 24 * 60 + 720,
}
STARTED = dt.datetime.now(dt.UTC)
# What the cell that needs Joel asks him, in a line, as its record says it
# for as long as it needs him.
ASKS = "Which room does it run in?"
# What opens a session's key, before its cell's address.
SESSION = "session:id-"
# The one cell whose session has ended, which so has nothing to join.
ENDED = "OLDONE"
# How long a cell told to close takes to end, in seconds: long enough that
# the line is read, and pictured, saying it is closing before its row goes.
ENDS = 6.0
# The watches of cells still open, each with the id its watch was asked by,
# and the addresses of the cells closed, which the node lists no more.
WATCHING: list[tuple[socket.socket, object]] = []
CLOSED: set[str] = set()
# What the walk says here of a boot: that the machine has just booted, and
# that its sessions are begun again. Between the two no session's cell is
# held; a node that never booted holds them from its start.
BOOTED = "standing-in-booted"
BEGUN = "standing-in-begun"
HOLDS = threading.Event()
HOLDS.set()
# The one cell whose session the node says it brings back while its cell is
# closed, and how it says so: that it waits to be started, and why.
RETURNS = "LAUNCH"
RETURNING = {"state": "waits", "why": "its machine is short of memory"}
# What the one cell the walk closes and then asks for says its session is for,
# after its quest's title, which is its name: what the node keeps of a session
# that ended, and all that says what it was about once its cell is gone.
WORKS = {"STEWRD": "what he is asked is listed once and stays until he answers it"}
# The fields the portal asks how each session stands by (src/node.rs's
# `states`), said whole as the lines' are: the last is the address its cell
# went by, which a line waiting on a cell knows its sessions by.
STANDS = [
    "state",
    "machine",
    "at",
    "presence.unreachableSince",
    "returning",
    "presence.worksOn",
    "presence.began",
    "address",
]
# The one cell whose session's log is on another machine, where a reader the
# node asks finds what it wrote: who wrote each line, the newest first, and
# how many older lines that reader says hold whatever words it found any of.
FAR = "ROOMS1"
FAR_WROTE = [
    ("model", "It answered on the second knock."),
    ("person", "Knock twice on the far room"),
    ("model", "The far room hears no knock yet."),
]
FAR_OLDER = 2
# What the stand-in for the desktop's shell asks, which no node is asked: it
# brought the sessions it names back.
REOPENED = "standing-in-reopened"
# How long a session brought back takes to run, in seconds: long enough
# that the line is read, and pictured, saying it is coming before its row
# returns.
RUNS = 6.0
# Where the one session that works outside a worktree does.
# What the stand-in for the node's command asks, which no node is asked: it
# was told to start the work it names. And the address the cell of that
# work is present at, a moment later.
SPROUTED = "standing-in-sprouted"
SPROUT = "SPROUT"
# The one work that starts only once the walk says so, the address its cell
# is present at once the walk says that has come, and what the walk says
# here of each: that the work starts, that its cell has come, and that the
# cell has gone.
STARTS_LATE = "Count What the Gate Turned Away"
LATE = "LATEST"
STARTS = "standing-in-starts"
COMES = "standing-in-comes"
GOES = "standing-in-goes"
STARTED_LATE = threading.Event()
FOLDERS = {"STEWRD": "/home/joel/notes"}
# The fence the one fenced session ran under, which is the cell the check
# closes and brings back, and how a session's record says it ran under none.
FENCED = {"LAUNCH": "strict"}
UNFENCED = "none"
# How long the cell that needs Joel has waited on him, which its row in the
# finder says as "2 h" for the half hour after the check starts.
WAITED = dt.timedelta(hours=2, minutes=30)
# The page the cell that needs Joel points him at, asking only that he see
# it: what its want says of the look, since when it has wanted it seen, as
# the node says an instant and as the harness names the want by it, and the
# cells whose look he has seen.
LOOK = {
    "title": "The mirror's plan for the hour",
    "kind": "page",
    "target": "https://tern.example/mirror/plan",
}
LOOKED = dt.datetime.now(dt.UTC) - WAITED
LOOK_SINCE = LOOKED.strftime("%Y-%m-%dT%H:%M:%SZ")
LOOK_WANT = LOOKED.strftime("look@%Y-%m-%dT%H:%M:%S.000Z")
LOOK_SEEN: set[str] = set()
# What the walk says here so that page is wanted seen once more.
WANTS_AGAIN = "standing-in-wants-again"
# The file another session points him at in its presence alone, raising no
# want: the session, the look as its entry says it, older than the page so
# it is listed under it, and the ids of such looks he has seen. The file is
# in his home, whole by its path, as a look of a session on this machine is;
# the check writes it, nothing here does.
NOTES_BY = "ROOMS1"
NOTES = {
    "id": "notes-on-the-rooms",
    "title": "Notes on linking the rooms",
    "kind": "file",
    "target": str(Path.home() / "notes-on-the-rooms.md"),
    "state": "waiting",
    "at": (LOOKED - dt.timedelta(minutes=30)).strftime("%Y-%m-%dT%H:%M:%SZ"),
    "raised": 2,
}
# The file a session on another machine points him at the same way, older
# again: the session, what the file says, and the look as its entry says
# it, whose path names nothing on this machine and whose `copy` names the
# quest whose folder holds the file wherever the quest is, its place in that
# folder and the sum of its bytes. The check writes that copy, as the
# node's share would bring it; nothing here does.
WHOLE_BY = "GATE01"
WHOLE_SAYS = "The gate ran on the room it built. Every check it names went green.\n"
WHOLE_AT = "attachments/the-gate-s-run.md"
WHOLE = {
    "id": "the-gate-s-run",
    "title": "How the gate ran on its room",
    "kind": "file",
    "target": f"/home/joel/quests/{ROOMS}/{WHOLE_AT}",
    "copy": {
        "quest": ROOMS,
        "path": WHOLE_AT,
        "sha256": hashlib.sha256(WHOLE_SAYS.encode()).hexdigest(),
    },
    "state": "waiting",
    "at": (LOOKED - dt.timedelta(minutes=60)).strftime("%Y-%m-%dT%H:%M:%SZ"),
    "raised": 3,
}
# The page a fourth session points him at the same way, the oldest, which
# asks him to pick: the session, the answers it offers, each by its label
# and what follows it, with no value apart from the label, and the look as
# its entry says it. Why it matters opens with one word wider than any
# side the check's window gives, an address forty steps deep, which a side
# breaks across rows; then fifty lines, more than a side has rows for and
# fewer than two pages of it, each one word so that a side of any width
# the check's window gives it holds one to a row.
WHICH_BY = "KEYS02"
WHICH_DEEP = "https://tern.example/keys/" + "/".join(f"step-{step:02}" for step in range(1, 41))
WHICH_MATTERS = " ".join(
    [
        WHICH_DEEP,
        *(
            f"room-{room:02}-is-keyed-after-room-{room - 1:02}-and-waits-a-day-for-it"
            "-while-the-node-cuts-its-key-and-says-so-to-the-rooms-beside-it"
            for room in range(1, 51)
        ),
    ]
)
WHICH_OFFERS = [
    ("The first room", "It is keyed now and the second waits a day."),
    ("The second room", "It is keyed now and the first keeps its old key."),
]
WHICH = {
    "id": "which-room-is-keyed-first",
    "title": "Which room is keyed first",
    "kind": "page",
    "target": "https://tern.example/keys/rooms",
    "state": "waiting",
    "at": (LOOKED - dt.timedelta(minutes=90)).strftime("%Y-%m-%dT%H:%M:%SZ"),
    "raised": 4,
    "matters": WHICH_MATTERS,
    "choices": [{"label": label, "description": follows} for label, follows in WHICH_OFFERS],
}
# Each look a presence alone says, by its id: the session that says it and
# its entry; the ids of those he has answered; and what each takes as his
# answer where that is more than that he saw it.
STOOD: dict[str, tuple[str, dict[str, object]]] = {
    str(NOTES["id"]): (NOTES_BY, NOTES),
    str(WHOLE["id"]): (WHOLE_BY, WHOLE),
    str(WHICH["id"]): (WHICH_BY, WHICH),
}
STOOD_SEEN: set[str] = set()
SEEN = ["seen"]
STOOD_TAKES = {str(WHICH["id"]): [label for label, _ in WHICH_OFFERS]}
# The look the session of the work the check starts says in its presence:
# its own screen, which is on its machine and nowhere else, so nothing is
# opened for it: it is read in that session's cell, and that he saw it is
# taken as any look's is.
SCREEN: dict[str, object] = {
    "id": "the-old-room-s-screen",
    "title": "The old room, as it is tidied",
    "kind": "terminal",
    "target": SPROUT,
    "state": "waiting",
    "at": LOOK_SINCE,
}
STOOD[str(SCREEN["id"])] = (SPROUT, SCREEN)
# The three lines every session keeps above its prompt: what it does now is
# the first of the two when a watch of it opens and the second MOVES seconds
# on, no key pressed.
LANDED = "The hourly build is green"
NOW = ("Reading what the build said", "Cutting the next build")
WAITS_ON = "Joel, to say which room it runs in"
MOVES = 5.0
# What two sessions say they do now in place of the first of NOW: so a word
# looked for across what every cell says is said by some and not by others,
# and by no cell's name.
DOING = {
    "ROOMS1": "Linking the rooms, the first pair again",
    "KEYS02": "Cutting the keys again",
}
# What two cells murmured in their quests' webs, the newest first: the cell,
# its words and how many minutes before one instant, one cell
# twice, which is more than a search lists of a cell with nothing typed, and
# the other in a word it says it does now. Then that instant in seconds, as a
# murmur's key and record say when: a murmur's key is the same each time it
# is listed.
MURMURS = [
    ("KEYS02", "Cut again, and handed to the rooms", 2),
    ("ROOMS1", "The first pair is linked", 9),
    ("ROOMS1", "Linking waits on the keys", 31),
]
TURNED_AT = 1_796_724_000
# What one session says it did lately, the newest first, each so many minutes
# before the last: more than a search lists of a cell with nothing typed.
DID = (
    "ROOMS1",
    [
        ("merge", "Link the Rooms a Pair at a Time"),
        ("pr", "Link the Rooms a Pair at a Time"),
        ("push", "rooms-link-in-pairs"),
        ("commit", "feat(rooms): link a pair at a time"),
    ],
)


def turned(address: str) -> str:
    """Give the instant a cell last took a turn, as the node's record of it says one."""
    at = STARTED - dt.timedelta(minutes=TURNS.get(address, 0))
    return at.strftime("%Y-%m-%dT%H:%M:%SZ")


def cell(of: tuple[str, str, str, str], *, needing: bool) -> dict[str, object]:
    """Give one cell's record, the one that needs Joel moving once he has answered it."""
    address, name, standing, quest = of
    return {
        "key": f"cell:{address}",
        "kind": "cell",
        "type": "session",
        "name": address,
        "title": f"\u03c0 - {name} - core.nix",
        "id": f"id-{address}",
        "standing": standing if needing or standing != NEEDS else "moving",
        "asks": ASKS if needing and standing == NEEDS else "",
        "quest": quest,
        "machine": AFAR if address == WHOLE_BY else MACHINE,
        "usage": {"last_turn": turned(address)},
    }


def machines() -> list[dict[str, object]]:
    """Give each machine the node knows, its own marked, as its list of machines does."""
    return [
        {"key": f"machine:{name}", "kind": "machine", "here": name == MACHINE}
        for name in (AFAR, MACHINE)
    ]


def cells(*, needing: bool) -> list[dict[str, object]]:
    """Give each open cell's record, as the node's watch of its cells does."""
    held = CELLS if HOLDS.is_set() else []
    return [cell(of, needing=needing) for of in held if of[0] not in CLOSED]


def receptors() -> list[dict[str, object]]:
    """Give each receptor's record, which the node's watch of its cells holds beside them."""
    return [
        {
            "key": f"cell:{source}@{MACHINE}",
            "kind": "cell",
            "type": "receptor",
            "name": f"{source}@{MACHINE}",
            "machine": MACHINE,
            "state": state,
            "counts": {"hour": hour, "today": today, "addressed": addressed},
            "wanted": wanted,
        }
        for source, state, hour, today, addressed, wanted in RECEPTORS
    ]


def talks() -> list[dict[str, object]]:
    """Give each thing Joel said, as the node's watch of its `said` kind does."""
    now = dt.datetime.now(dt.UTC)
    records = []
    for nth, (address, text, minutes, became, why) in enumerate(SAID):
        at = (now - dt.timedelta(minutes=minutes)).strftime("%Y-%m-%dT%H:%M:%SZ")
        record: dict[str, object] = {
            "key": f"said:said-{nth}",
            "kind": "said",
            "talk": f"said-{nth}",
            "address": address,
            "machine": MACHINE,
            "text": text,
            "at": at,
        }
        for mark in became:
            record[mark] = {"at": at, "why": why} if mark == "failed" else at
        records.append(record)
    return records


def presence(now: str, address: str) -> dict[str, object]:
    """Give a session's presence: the three lines it keeps, where it works and its fence."""
    said = {"landed": LANDED, "now": now, "waitingOn": WAITS_ON}
    works = FOLDERS.get(address, f"/home/joel/core.nix/trees/{address.lower()}")
    strip = {line: {"text": text} for line, text in said.items()}
    return {"strip": strip, "cwd": works, "fence": FENCED.get(address, UNFENCED)}


def session(address: str, command: list[str]) -> dict[str, object]:
    """Give the record of a cell's session, held here and joined by the command, or ended."""
    if address == ENDED:
        return {"key": f"{SESSION}{address}", "here": True, "state": "ended"}
    return {
        "key": f"{SESSION}{address}",
        "held": f"h-{address}",
        "here": address != WHOLE_BY,
        "attach": command,
        "presence": presence(DOING.get(address, NOW[0]), address),
    }


def events(address: str) -> dict[str, object]:
    """Give what a session says it did lately, as its record holds it: nothing for most."""
    if address != DID[0]:
        return {}
    did = [
        {
            "at": f"2026-12-08T20:{59 - minutes:02}:00Z",
            "what": what,
            "where": "github:rooms/core.nix",
            "title": title,
        }
        for minutes, (what, title) in enumerate(DID[1])
    ]
    return {"events": did}


def lines() -> list[dict[str, object]]:
    """Give each session with its three lines and what it did, as the node lists them cut so.

    One that has ended keeps none, and is listed by its key alone; every
    other runs here but one, and four say a look their presence alone
    points him at, each until he has answered it.
    """

    def strip(address: str) -> dict[str, object]:
        if address == ENDED:
            return {}
        kept = presence(DOING.get(address, NOW[0]), address)
        unseen = [(by, look) for seen, (by, look) in STOOD.items() if seen not in STOOD_SEEN]
        said = [look for by, look in unseen if by == address]
        looks = {"looks": said} if said else {}
        return {"here": address != WHOLE_BY, "presence": {"strip": kept["strip"]} | looks}

    def wants(standing: str, address: str) -> dict[str, object]:
        if standing != NEEDS or address in LOOK_SEEN:
            return {}
        ask = {"look": LOOK, "choices": [{"value": "seen", "label": "Seen"}], "raised": 1}
        return {"wants": {"kind": "look", "since": LOOK_SINCE, "ask": ask}}

    return [
        {"key": f"{SESSION}{address}", "kind": "session"}
        | strip(address)
        | events(address)
        | wants(standing, address)
        for address, _, standing, _ in CELLS
    ]


def answers(asked: dict[str, object]) -> bool:
    """Say whether a steer is Joel's answer to a want, which closes no cell."""
    steer = asked.get("steer")
    return isinstance(steer, dict) and steer.get("act") == "answer"


def saw(asked: dict[str, object]) -> dict[str, object]:
    """Take Joel's answer to the look a cell points him at, or refuse any other.

    The harness takes one only for the want it raised, by the name it gives
    that want and the raising it counts, and only as Joel's; or, for a look
    its presence alone says, by that look's id and the raising its entry
    says, and never by both names at once. It takes that he saw a look
    that asks no more, and of one that offers answers only one of those,
    whole.
    """
    steer = asked.get("steer")
    given = steer if isinstance(steer, dict) else {}
    address = str(asked.get("address"))
    needing = [of[0] for of in CELLS if of[2] == NEEDS and of[0] not in LOOK_SEEN]
    looked = str(given.get("look"))
    by, entry = STOOD.get(looked, ("", {}))
    if "look" in given:
        asking = [by] if entry and looked not in STOOD_SEEN else []
        named = {"look": looked, "want": None, "raised": entry.get("raised")}
    else:
        asking, named = needing, {"want": LOOK_WANT, "look": None, "raised": 1}
    said = named | {"from": "joel"}
    told = {name: given.get(name) for name in said}
    takes = STOOD_TAKES.get(looked, SEEN)
    answered = given.get("value") in takes and isinstance(given.get("at"), str)
    if address not in asking or told != said or not answered:
        return {"error": {"code": "refused", "message": f"{address} asks something else now"}}
    if "look" in given:
        STOOD_SEEN.add(looked)
    else:
        LOOK_SEEN.add(address)
    return {"steered": {"machine": MACHINE}}


def murmurs(fields: object) -> list[dict[str, object]]:
    """Give what the cells murmured, as the node lists its `murmur` kind cut to `fields`."""
    records = []
    for address, text, minutes in MURMURS:
        at = TURNED_AT - 60 * minutes
        whole: dict[str, object] = {"writer": address, "machine": MACHINE, "at": at, "text": text}
        named = fields if isinstance(fields, list) else list(whole)
        kept = {name: said for name, said in whole.items() if name in named}
        records.append({"key": f"murmur:{address}:{at}", "kind": "murmur"} | kept)
    return records


def waits(*, needing: bool) -> list[dict[str, object]]:
    """Give each session that wants Joel with since when, as the node lists them cut to that."""
    since = dt.datetime.now(dt.UTC) - WAITED
    return [
        {
            "key": f"{SESSION}{address}",
            "kind": "session",
            "wants": {"since": since.strftime("%Y-%m-%dT%H:%M:%SZ")},
        }
        for address, _, standing, _ in CELLS
        if needing and standing == NEEDS
    ]


def holds() -> list[dict[str, object]]:
    """Give each session with its hold and machine, as the node lists them cut to those."""
    held = [address for address, _, _, _ in CELLS if address not in CLOSED and address != ENDED]
    records: list[dict[str, object]] = []
    for address in held:
        record: dict[str, object] = {"key": f"{SESSION}{address}", "kind": "session"}
        records.append(record | {"held": f"h-{address}", "machine": MACHINE})
    return records


def states() -> list[dict[str, object]]:
    """Give each session with how it stands, as the node lists them cut to that.

    A session keeps its record once its cell has gone, so one a steer closed is
    listed still, ended as of now, as the one whose session ended is. The one
    the node brings back says so beside that, for as long as its cell is closed.
    One that says what it is for says so after its quest's title, its name.
    """
    now = dt.datetime.now(dt.UTC).strftime("%Y-%m-%dT%H:%M:%SZ")
    records: list[dict[str, object]] = []
    for address, name, _, _ in CELLS:
        state = "ended" if address in CLOSED or address == ENDED else "idle"
        record: dict[str, object] = {"key": f"{SESSION}{address}", "kind": "session"}
        if address == RETURNS and address in CLOSED:
            record |= {"returning": RETURNING}
        if address in WORKS:
            record |= {"presence": {"worksOn": f"{name}: {WORKS[address]}"}}
        stands = {"state": state, "machine": MACHINE, "at": now, "address": address}
        records.append(record | stands)
    return records


# The fields the portal asks a session's lines by (src/node.rs's LINES): its
# three lines, what it did, what it points him at by a want or in its
# presence, which no session here does, the machine its presence says it
# was relayed from, which none here says, and what a to-do is read from, which
# none here says either. Said whole, so an ask that changes is answered as no
# lines at all and the walk says so, rather than passing on a list nobody
# asked for.
WANTS = [
    "kind",
    "since",
    "said",
    "asked",
    "ask.look",
    "ask.choices",
    "ask.raised",
    "ask.allowOther",
    "ask.recommended",
    "panel",
]
FIELDS = ["here", "presence.strip", "presence.looks", "events"]
TO_DOS = [
    "presence.toDos",
    "presence.toDosHeld",
    "presence.quest",
    "presence.state",
    "presence.ended",
    "state",
]
LINES = [
    *FIELDS,
    *(f"wants.{field}" for field in WANTS),
    "presence.relayedFrom",
    *TO_DOS,
]


def listed(fields: object, *, needing: bool) -> list[dict[str, object]]:
    """Give the node's sessions cut to `fields`: lines, holds, states, or their waits."""
    if fields == LINES:
        return lines()
    if fields == STANDS:
        return states()
    return holds() if fields == ["held", "machine"] else waits(needing=needing)


def words(named: object) -> list[str]:
    """Give the words a recall names for a session, none where it names no list of them."""
    return [word for word in named if isinstance(word, str)] if isinstance(named, list) else []


def holding(sought: dict[object, object]) -> list[dict[str, object]]:
    """Give the lines the far cell wrote that hold the words `sought` names, the newest first."""
    every, some = words(sought.get("all")), words(sought.get("any"))
    return [
        {"entry": f"far{nth}", "nth": 0, "who": who, "text": text}
        for nth, (who, text) in enumerate(FAR_WROTE)
        if all(word in text.lower() for word in every)
        and (not some or any(word in text.lower() for word in some))
    ]


def recalled(sessions: object) -> dict[str, object]:
    """Answer a recall of `sessions` as a node does: the far cell's lines, the rest unread."""
    found: list[dict[str, object]] = []
    unread: list[object] = []
    for sought in sessions if isinstance(sessions, list) else []:
        if not isinstance(sought, dict):
            continue
        if sought.get("id") != f"id-{FAR}":
            unread.append(sought.get("id"))
            continue
        lines = holding(sought)
        older = FAR_OLDER if lines else 0
        found.append({"id": sought.get("id"), "lines": lines, "older": older})
    return {"recalled": found, "unread": unread}


def sprouted(work: str) -> dict[str, object]:
    """Give where some work started: at once, or once the walk says so for the one that waits."""
    if work != STARTS_LATE:
        return {"machine": MACHINE, "held": f"h-{SPROUT}"}
    STARTED_LATE.wait()
    return {"machine": MACHINE, "held": f"h-{LATE}"}


def came() -> None:
    """Hold the cell of the work that started late, and tell every watch of cells."""
    CELLS.append((LATE, STARTS_LATE, "moving", ""))
    watches_hear({"changed": [cell(CELLS[-1], needing=False)]})


def went() -> None:
    """Hold the cell of the work that started late no more, and tell every watch of cells."""
    CELLS[:] = [of for of in CELLS if of[0] != LATE]
    watches_hear({"gone": [f"cell:{LATE}"]})


# What the walk says of the node itself, by asks no node has, and what each does here.
TOLD = {
    BOOTED: HOLDS.clear,
    BEGUN: HOLDS.set,
    WANTS_AGAIN: LOOK_SEEN.clear,
    STARTS: STARTED_LATE.set,
    COMES: came,
    GOES: went,
}


def besides(asked: dict[str, object]) -> dict[str, object]:
    """Give the answer to what is asked of no cell: its machines, a recall, a stand-in's word."""
    if (asked.get("ask"), asked.get("kind")) == ("list", "machine"):
        return {"records": machines()}
    if asked.get("ask") == "recall":
        return recalled(asked.get("sessions"))
    if asked.get("ask") == REOPENED:
        return {"reopened": len(shut(asked.get("sessions")))}
    if asked.get("ask") == SPROUTED and isinstance(asked.get("work"), str):
        return {"sprouted": sprouted(str(asked.get("work")))}
    if (does := TOLD.get(str(asked.get("ask")))) is not None:
        does()
        return {str(asked.get("ask")): True}
    return {"error": "not here"}


def begun(sprout: object, realm: str) -> dict[str, object]:
    """Give the node's answer to its own `Sprout`, as its command's stand-in answers that work."""
    asked = sprout if isinstance(sprout, dict) else {}
    if asked.get("surface") != "portal":
        return {"Err": "the stand-in node takes a sprout on its socket of the window alone"}
    words = ["--realm", realm, "sprout", "-o", "json"]
    words += ["--need=cloud"] if asked.get("needs") == ["cloud"] else []
    words += [f"--in={asked['folder']}"] if "folder" in asked else []
    work = asked.get("words")
    words += ["--", *(work if isinstance(work, list) else [])]
    ran = subprocess.run(["mycelium", *words], capture_output=True, text=True, check=False)
    return json.loads(ran.stdout)


def answered(asked: dict[str, object], command: list[str], quiet: Path) -> dict[str, object]:
    """Give the node's answer to one thing asked of it, none needing Joel once `quiet` is there."""
    said: dict[str, object] = {"id": asked.get("id")}
    keys = asked.get("keys")
    needing = not quiet.exists()
    if asked.get("ask") == "hello":
        said |= {"version": 1, "domain": "node"}
    elif (asked.get("ask"), asked.get("kind")) == ("watch", "said"):
        said |= {"records": talks()}
    elif asked.get("ask") == "watch" and asked.get("kind") != "session":
        said |= {"records": [*cells(needing=needing), *receptors()]}
    elif asked.get("ask") in ("get", "watch") and isinstance(keys, list):
        said |= {
            "records": [
                session(key.removeprefix(SESSION), command)
                for key in keys
                if isinstance(key, str) and key.startswith(SESSION)
            ]
        }
    elif asked.get("ask") == "list" and asked.get("kind") == "session":
        said |= {"records": listed(asked.get("fields"), needing=needing)}
    elif (asked.get("ask"), asked.get("kind")) == ("list", "murmur"):
        said |= {"records": murmurs(asked.get("fields"))}
    elif asked.get("ask") == "steer" and asked.get("address") == ENDED:
        said |= {"error": {"code": "not-found", "message": f"no session is at {ENDED}"}}
    elif asked.get("ask") == "steer" and answers(asked):
        said |= saw(asked)
    elif asked.get("ask") == "steer":
        said |= {"steered": {"machine": MACHINE}}
    else:
        said |= besides(asked)
    return said


def moved(stream: socket.socket, asked: dict[str, object]) -> None:
    """Tell a watch of sessions that what each does now has moved, if it is still open."""
    keys = asked.get("keys")
    watched = keys if isinstance(keys, list) else []
    changed = [
        {"key": key, "presence": presence(NOW[1], str(key).removeprefix(SESSION))}
        for key in watched
    ]
    said = {"id": asked.get("id"), "changed": changed}
    with contextlib.suppress(OSError):
        stream.sendall((json.dumps(said) + "\n").encode())


def watches_hear(heard: dict[str, object]) -> None:
    """Tell every watch of cells still open what became of some, each by the id it asked by."""
    for stream, watch in WATCHING:
        with contextlib.suppress(OSError):
            stream.sendall((json.dumps({"id": watch} | heard) + "\n").encode())


def closed(address: str) -> None:
    """Tell every watch of cells still open that the cell at this address has gone."""
    CLOSED.add(address)
    watches_hear({"gone": [f"cell:{address}"]})


def shut(sessions: object) -> list[tuple[str, str, str, str]]:
    """Give the closed cells whose sessions are among those named, each under its own fence."""
    named = sessions if isinstance(sessions, list) else []
    return [
        of
        for of in CELLS
        if of[0] in CLOSED and {"id": f"id-{of[0]}", "fence": FENCED.get(of[0], UNFENCED)} in named
    ]


def reopened(sessions: object, quiet: Path) -> None:
    """Hold again each closed cell whose session is named, and tell every watch of cells."""
    back = shut(sessions)
    for of in back:
        CLOSED.discard(of[0])
    if back:
        watches_hear({"changed": [cell(of, needing=not quiet.exists()) for of in back]})


def present(work: object, quiet: Path) -> None:
    """Hold a cell of the work asked for, named by it, and tell every watch of cells."""
    CELLS.append((SPROUT, str(work), "moving", ""))
    watches_hear({"changed": [cell(CELLS[-1], needing=not quiet.exists())]})


def serve(stream: socket.socket, command: list[str], quiet: Path) -> None:
    """Answer each line one connection asks, until it closes."""
    with stream, stream.makefile("r") as lines:
        for line in lines:
            asked = json.loads(line)
            itself = asked.get("Sprout")
            said = begun(itself, quiet.stem) if itself else answered(asked, command, quiet)
            stream.sendall((json.dumps(said) + "\n").encode())
            if (asked.get("ask"), asked.get("kind")) == ("watch", "session"):
                later = threading.Timer(MOVES, moved, args=(stream, asked))
                later.daemon = True
                later.start()
            if (asked.get("ask"), asked.get("kind")) == ("watch", "cell"):
                WATCHING.append((stream, asked.get("id")))
            if BEGUN in said:
                watches_hear({"changed": cells(needing=not quiet.exists())})
            if "steered" in said and not answers(asked):
                ends = threading.Timer(ENDS, closed, args=(str(asked.get("address")),))
                ends.daemon = True
                ends.start()
            if "reopened" in said:
                runs = threading.Timer(RUNS, reopened, args=(asked.get("sessions"), quiet))
                runs.daemon = True
                runs.start()
            if "sprouted" in said and asked.get("work") != STARTS_LATE:
                starts = threading.Timer(RUNS, present, args=(asked.get("work"), quiet))
                starts.daemon = True
                starts.start()


def main() -> None:
    """Listen on the socket named and answer every connection, each on a thread of its own."""
    path, command = Path(sys.argv[1]), sys.argv[2:]
    path.unlink(missing_ok=True)
    with socket.socket(socket.AF_UNIX) as listener:
        listener.bind(str(path))
        listener.listen()
        while True:
            stream, _ = listener.accept()
            served = (stream, command, path.with_suffix(".answered"))
            threading.Thread(target=serve, args=served, daemon=True).start()


if __name__ == "__main__":
    main()
