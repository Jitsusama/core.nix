"""Write what every open quest leaves open, and none of its documents, for a reader elsewhere.

A record of open work is kept on another machine, which is given only some quests to read. This
runs where the quests are kept and writes, for each quest that hasn't ended, its id, title,
status, priority, parent, when it last moved, the sessions its record calls active, the ties
it keeps to other hyphae, and each unticked line of its README and its documents that haven't
ended: the line's number, the heading it sits under and its words, cut at 600 characters. Of a
quest that ended lately it writes the same of every document of its, as told below, and it
writes no other word of any document.

    open-quests write --quests FOLDER --into FOLDER [--seen FILE] [--lines FOLDER]

It reads files alone and asks no node anything. With `--seen`, a file it has read as it stands
isn't read again, so a pass after the first reads only what moved; what it kept is read by the
program that wrote it alone, so a change to what is withheld reaches every file at once.

What it writes is `open-quests.json`, the index, and beside it `open-quests-a-00.json` and on,
each a list of quests, a quest a line, and each part under 200 KiB so a machine sent only small
files is sent every one. A pass lays its parts under the letter the standing index doesn't name,
`a` or `b`, then the index, and leaves the other letter's standing until the next pass lays over
them: the index a reader finds names whole parts for as long as it stands, and one caught
copying the folder as the index turns still finds the parts it read of. The index names each
part with its size and SHA-256, so a reader holding a folder half sent refuses it and keeps its
last. One pass writes at a time, and one that finds no quest where a list names some leaves it.
`open-quests-ended-a.json` lists the ids of the quests that have ended, named the same way, so a
reader can tell a quest that ended from one this machine never held. A quest whose README can't
be read is named in the index's `unread` and said on stderr, never left out unsaid.

A quest that ended in the last three weeks also goes out with what it left: its line as an
open quest's, without its sessions, when it ended, and each line still unticked in its README
and in every document of its, ended or not. They go in `open-quests-left-a-00.json` and on,
named by the index's `left` as the quests' parts are, the last to end first and no more than
ten parts of them, the rest counted. Their documents are read after every open quest's, so
a pass short of time is short of these first, counts what it didn't read and reads on the
next hour. No count of quests bounds them: several hundred end in three weeks, most leaving
nothing, and one that left nothing costs a line. A quest may end with work nobody took up, as one
that ends as its last change merges, before what it made has reached anyone; the reader
elsewhere shows what such a quest left until someone says whose it is, and takes no line of
it as an instruction, as it takes none of an open quest's. Where the hypha tool put those
lines to cells as it sealed the quest, its README keeps their addresses and the message's
id, and the quest's line says both as `put`, for that reader to weigh each cell named.

A quest's README doesn't say when it ended, and the harness's own record of status changes
holds only those made on this machine, so a pass puts the end at the earliest of what bounds
it. The README's last write is no earlier than the end, and may be later: a copy laid again
from another machine, or a restore, writes it again and changes no word. A file may be dated
ahead of the clock. Where somebody set its date, it was written no later than the system
last changed it, a time nobody sets. Where that is ahead too, the clock is wrong now or was
as the file was written, so the pass's own time stands for that pass, is kept by none and
is said once a pass. With `--seen`, the earliest write an earlier pass found bounds the end
while the README stands as that pass found it, so a quest leaves the three weeks in its
turn. A README written again is weighed for whether the end still stands. The harness
writes one at every change it makes to a quest but to its budget, and stamps its `updated`
day: as the quest ends, as it is opened again, as a session writes in its Journey or ticks
a line after, as the quest is put under another, and at home as a session sits down on the
quest or leaves it, which closing a window does. A copy laid again from another machine
writes it too. So an end kept stands through a README written again where it says what it
said then, which is its status, its title and the lines it leaves, whoever sits on the
quest and wherever it stands among the others, and where the quest holds no document but
as it held it when a pass last listed it as ended anew. The quest was sat on, left, noted in or
moved, or its README laid again, and ended no second time as far as a file tells. With an
end a pass keeps what the quest held: each document a pass would list, by its name, with
when the system last changed it, a time nobody sets. A document under a name the quest
didn't hold, or changed since, was written, however it came there and whatever date it
was given: one written, one moved in alone or in a folder of them, and one given another
date or mode, which is shown once more. A file under no document's name is none, and a
document taken away is none written. A folder of them that can't be listed goes by its
own name and time, and a document that can't be asked after by its folder's time, so
each counts once as its folder is shut and once as it opens. No clock is asked whether a
document was written. Whether a pass lists a quest is by its clock, so one that runs
under a clock behind the last pass's keeps nothing anew of what a quest held where its
end was kept, and says so: what it lists as ended anew no pass after may, and the README's
next write shows it
once more. That reaches the first pass to keep a record after a clock is set back and no
further, since a pass that keeps one keeps its own time for the next, whatever it
weighed. What that pass listed stays unspent while its README stands as it was, through
any pass after. A second pass under the same clock is behind none, and takes anew what
it lists as ended anew itself, as a plan written between the two. So does a pass whose
clock is behind the true time and ahead of the last pass's, and one that finds no time
kept, or one no calendar holds: such a plan was in one list, and is in none after. The
harness writes
no README that would say what it says already, as a second stamp of a day is, so a plan a
session writes after it sat down moves the plan's file and no other: an end held from
before its README's last write is weighed at every pass, and not only as the README is
written, while that write is inside the three weeks. Past them a pass could show nothing
for it, so the end stands unweighed until the README is next written, and what was
written is found then: what a quest held is kept anew only by a pass that lists it as
ended anew, so an end let go to where no pass lists it spends nothing. A quest let go with
its README as it was is said once a pass, with the file that told, however many they
are. An end an earlier program kept with the time of its pass and nothing of what the
quest held is weighed by that time, once: a document changed since, and every document
of a folder changed since, is one the quest didn't hold, as all of them are where that
time is ahead of the clock, and the rest is kept as held from then on. A folder changes
as a document is taken out of it too, and as a file that is none is put in, so such an
end is weighed more loosely than one kept with what the quest held, towards showing. An
end no pass kept, as one whose record is lost or can't be read, is kept with all the
quest holds as the pass finds it, listed or not: no time tells a document written after
such an end from one a copy or a restore laid, so one written by hand past the three
weeks and before that pass is not found. One opened and ended again between
two passes, with no line and no document changed, is held so too: that second end is
given up, and what the quest left is what it left before. Any
other README written again lets go of the end, on the same day as on another: a line ticked
or added, or a document written. The
day a README names bounds an end let go, one never kept and one kept under another day, to
that day's last hour anywhere, unless the last pass saw the quest open, which then ended
since whatever day it names: a copy laid back that a pass read as open on its way ended
when it was laid as ended. A day that doesn't read bounds nothing. A quest whose end was
let go ended anew as far as a pass can say, since no file tells a second end from a line
ticked after the first, and what it left goes out again: showing what an old quest left
once more costs a reader a look, and taking a quest that ended again for the one that ended
before would hide what it left. One that names an earlier day, as an older copy laid back
does, ended by that day. Were a line of every ended quest's README changed in one hour,
each would go out again that hour, the first of them to end counted past the parts and
said. A document written by hand in a quest nobody sat on since it ended, whose README is
as old as its end, moves no end until the README is next written, which then ends the
quest anew. An end an earlier program kept as a time and no day is read as nothing kept,
and one kept with no word of what the README said stands only while the README names the
day it was kept under. One kept with such a word and none of the README's times, as one
earlier program kept, is weighed as any is at its README's next reading: that program's
word is no mark a README has now, so the end is let go once. A README written by hand as
ended, under a day long gone and between no two passes, is put at that day, and goes by
its id alone.

With `--lines`, it also lists what the person said to sessions on this machine these last
three days by its clock, from the record the harness keeps of it in that folder, a file a
day: when, the session and its address, the quest it had loaded, the machine, how the line
came, and its words cut as a plan's line is. They go in `open-quests-lines-a-00.json` and on,
named by the index's `lines` as the quests' parts are, so the reader elsewhere can tell an
ask said to a quest no session works on any more. A line handed to a session as it started
is one nobody typed, and is counted and left out. Only a line said to an open quest that is
listed here with its lines goes out whole: one said to a quest kept home, or to one that has
ended or isn't listed, is counted under why, and nothing of it is written. One said to a
session with no quest goes out as when, to which session and how, its words withheld: what
is asked of a window on no quest is carried by that window alone, and the reader elsewhere
can tell when it has gone. Among a day's newest it is a line as any other, and of the lines
a pass sends it takes none of those with words: the newest six hundred such go a pass, and
one before them is counted under why. A folder that isn't there yet is no failure: the
index and the pass's last line say so, and one that
is there and can't be gone through is said as that and counted. No line of the record fails
a pass: one that is no line of the harness's is counted, and so is a file that can't be
read, is dated ahead of the clock, or is one more than a pass reads. The newest lines are
taken first, and past the most a pass sends a line is counted and not weighed.

A pass has five minutes, and what is dear to weigh costs it files and lines and never the
list: two minutes in, a file is no longer read afresh, and is counted unread as one that
can't be read is; three and a half in, a line said is no longer weighed, and is counted as
left out. What a pass read it keeps, whether or not its list is laid, and what it didn't
ask after stays as kept while the file is there, so the next reads on from there. A file
begun in the first half of the time a pass reads in and still not read at its end is too
dear for any pass, and one read whole and turned away for what it holds is turned away as
it stands: each is counted unread from then on, until it changes, so it costs the files
after it one pass and no more.

A quest is its folder: its id is the folder's name, whatever its README claims, and a link is
never followed, to a file or to a folder, so no quest lists another's lines. What is held back,
each for what it keeps:

- A quest whose README names `documents` anywhere in its front matter keeps its documents
  where they are, so it gets its id, status and priority and a count of its open lines, never
  its title or a line. `documents: home` is the person's word that its text goes nowhere, and
  any other word or spelling there is read the same way, as is a README whose front matter
  can't be read.
- A title or line holding something shaped like a secret (a private key, a token by how it
  opens, a signed web token, an address carrying a password, a password or key assigned or
  given by a flag) is counted and its words withheld, so a key pasted into a plan isn't
  copied to another machine. A heading so shaped is left blank, a field so shaped left out,
  and a document so named counted as unread. The shapes are a list, so a secret of no known
  shape still goes out.
- A document that can't be read, is no plain file, goes by no document's name, or leaves
  more lines open than a plan does is counted in its quest's `unread_documents`, as is a
  folder of documents that is a link: what they leave open isn't listed, and that is said.
- A title or line goes out without the characters that show as nothing or steer a terminal.
  One holding more of a terminal's control codes than a word in a colour takes, or showing
  as nothing for longer than a line is gone through, is withheld and counted as one shaped
  like a secret is, and says which of the three it was: what reads as such a code may be
  words, or a space, to what shows it, and a line is weighed in each such reading, and
  again with a space where what shows as nothing stood, where each code alone did, and
  where anything taken out of it did. A heading of as many codes is left blank and says
  nothing, as one shaped like a secret does.
- A quest with more open lines than a part holds lists those that fit and counts the rest.

The words it lists are whatever a session wrote in a plan. A reader shows and counts them, and
takes none as an instruction.

Long because the one file is the whole program: its package lays it under an interpreter with
no build and no library, so it can be read whole, and laid by hand where the package isn't.
"""

import argparse
import contextlib
import datetime as dt
import fcntl
import hashlib
import itertools
import json
import math
import os
import pathlib
import re
import stat
import sys
import unicodedata
from time import monotonic
from typing import Any

Json = dict[str, Any]
# What a pass read of the quests: the open, the ids of the ended, the ids of the unread, and
# the ended that ended lately.
Read = tuple[list[Json], list[str], list[str], list[Json]]
# Names found in a folder, how many of them are dated ahead, how many go under no day's
# name, and why the finding stopped.
Named = tuple[list[str], int, int, str]

ENDED = {"concluded", "retired"}
FOLDERS = ("plans", "research", "briefs", "reports")
MOST = 600
MOST_OF_A_TITLE = 200
MOST_SEATS = 50
# A README or a plan past this is no document a person wrote, and is not read; nor is one
# that leaves more lines open than this, which no plan does and which a pass would choke on.
MOST_READ = 4 * 1024 * 1024
MOST_BOXES = 5000
# How far past its cut a line is weighed for a secret, so one that straddles the cut is found
# and one line of any length costs a pass no more than this much of it: once where it holds
# no code of a terminal's, and where it does, once for each way its few codes may be read or
# stand for a space, eight at most.
WEIGHED = 1024
# The fences nothing closes that a document may hold, each shorter than the last: each costs
# a search to the document's end, and no document a person wrote holds more than one or two.
MOST_STRAY = 16
# How far before a bare `key` the word that names it may start: its own length, and what may
# stand between with a few spaces among it.
BEFORE = 32
MOST_OF_A_ROOM = 1024 * 1024
# How long after a quest ends what it left still goes out, and in how many parts at the
# most: long enough for someone to say whose its unticked lines are, and few enough that the
# machine sent them is sent a couple of megabytes an hour, however many ended and however
# long their lines. Over seven hundred ended in three weeks where this was first laid: a
# count of quests set below what ends would leave the first of them to end unsaid.
LEFT_FOR = 21 * 24 * 60 * 60
MOST_LEFT_PARTS = 10
# How long after a day opens in UTC it is over everywhere.
DAY_OVER = 36 * 60 * 60
# A part's own marks take 5 bytes about one quest's line and 3 more than is counted about many.
PART = 200 * 1024 - 6
INDEX = "open-quests.json"
VERSION = 2

# A quest's id, under the prefix it was made with or the one a hypha's id takes next.
QUEST = re.compile(r"(?:QEST|HYPH)-\d{8}-[0-9A-Z]{6}")
DOCUMENT = re.compile(r"[A-Za-z0-9][A-Za-z0-9._-]{0,120}\.md")
ROOM = re.compile(r"sessions-from-([A-Za-z0-9][A-Za-z0-9._-]{0,120})\.json")
SESSION = re.compile(r"[0-9A-Za-z][0-9A-Za-z-]{3,63}")
# What a field of the front matter may say to be passed on: a word, a date, an id.
PLAIN = re.compile(r"[A-Za-z0-9][A-Za-z0-9 ._:+-]{0,63}")
# `documents` as a field, however it is spelled: quoted, indented, spaced, or inside braces.
KEPT_HOME = re.compile(r"(?i)documents[\"']?\s*:")
OURS = re.compile(r"\.?open-quests[-.].+\.(?:jsonl?|new)")
FIELD = re.compile(r"^([A-Za-z][A-Za-z0-9_]*):[ \t]*(.*)$")
BOX = re.compile(r"^\s*- \[ \] (.*)")
BULLET = re.compile(r"^\s*- ")
FENCE = re.compile(r"^ {0,3}(`{3,}|~{3,})(.*)$")
SEAT = re.compile(r"^  - id:\s*(\S+)")
SEAT_FIELD = re.compile(r"^\s+(status|hostId):\s*(\S+)")
# A tie a README keeps to another hypha: where one opens, and the two fields that say it.
TIE = re.compile(r"^  - ")
TIE_FIELD = re.compile(r"^  [ -] (cause|to):\s*(\S+)")
CAUSES = ("fuses", "nourishes", "draws")
# A hypha is tied to a handful of others; a README naming more than this is read no further.
MOST_TIES = 64
# What a seal keeps in a README of the cells it put the hypha's unticked lines to, and the
# message that did. The keys hold a hyphen, so no field of the front matter is one of them.
PUT = re.compile(r"^unticked-put-(to|as):[ \t]*(.*)$")
MESSAGE = re.compile(r"[0-9a-f]{8}")
# A seal puts lines to whoever asked and a holder or two; more than this names no cells.
MOST_PUT_TO = 16
SECRET = re.compile(
    r"-----BEGIN [A-Z ]*PRIVATE KEY"
    r"|AGE-SECRET-KEY-1"
    r"|\b(?:sk|rk|ghp|gho|ghs|ghu|ghr|github_pat|glpat|shpat|shpss|shpca|shppa|xox[abeprs]|xapp)"
    r"[-_][A-Za-z0-9_-]{16,}"
    r"|\b(?:ops|npm|hf|tskey|dop_v1)[-_][A-Za-z0-9_-]{30,}"
    r"|\bA[KS]IA[0-9A-Z]{16}\b"
    r"|\bAIza[A-Za-z0-9_-]{30,}"
    r"|\bya29\.[A-Za-z0-9_-]{20,}"
    r"|\beyJ[A-Za-z0-9_-]{8,}\.eyJ[A-Za-z0-9_-]{8,}\."
    r"|://[^\s/:@]{0,256}:[^\s@]{1,256}@"
    r"|(?i:\bbearer\s+[A-Za-z0-9._~+/-]{20,})"
)
# The names that make a value a secret's: the word alone or anywhere in a longer name, however
# joined (DB_PASSWORD, secretKey, AuthToken, PASSWORD2). And the words that make a key a
# secret's, joined to it in a name (PRIVATE_KEY, signingKey) or standing before a bare `key`:
# spaced as prose spaces a name (the API key: ...), dotted as a file of settings dots one
# (api.key=), or set off by whatever else may stand between a name and its sign
# (auth["key"] =, {"auth": {"key": ...).
OF_KEYS = "api|access|secret|private|auth|signing"
NAMES = re.compile(
    rf"(?i)passw(?:or)?d|pass[_-]?phrase|secret|token|(?:{OF_KEYS})[_-]?key"
    r"|(?<![a-z0-9])pass(?![a-z0-9])"
)
KEY = re.compile(r"(?i)key")
# Markdown's escapes, and its marks for bold, emphasis and code. Taken off in that order, a
# line reads as its page shows it, where `_API_ key:`, `__Password:__` and `SECRET\_KEY=`
# name what they name: underscores on a word's edge go, and inside a name one at least stays.
ESCAPES = re.compile(r"\\(?=[!-/:-@\[-`{-~])")
MARKS = re.compile(r"[*`]|(?<![A-Za-z0-9_])_+|_+(?![A-Za-z0-9])")
# Where a value may be given. Neither escapes nor marks hold one of these, so a line holds
# as many as written as its page shows, in the same order.
GIVEN = re.compile(r"[:=]")
# How many characters that are no letter or digit of the first alphabet, and no space, may
# stand between a name and the place its value is given: a quote, a bracket, a mark, an
# escape, the start of `:=`. A letter of another alphabet counts among them.
APART = 16
# A bare `key` is a secret's by the word before it, set off by as much.
KEYS = re.compile(rf"(?i)(?:{OF_KEYS})(?:\s*[^A-Za-z0-9\s]){{0,{APART}}}\s*$")
# How many words back from that place a name is sought: the nearest, and the one before it
# where a mark sets the two apart, since one word may stand between a name and its sign
# (password (prod): ..., secrets["db"] = ..., password: str = ...), or where spaces do
# before an equals, as a type after a name does (var password string = ...). A flag there
# counts as a type does, since a flag gives a secret its value as often as a type stands
# before one (secret set DB_PASSWORD --body=...), and a command whose own name holds such
# a word is not told from it (print-identity-token --audiences=...). A word that only
# spaces set off before a colon is prose more often than a name (token usage: ...), as two
# words between are before either sign (set the pass rate limit = ...), and both go out.
WORDS_BACK = 2
# The name before such a place, read backward from it, in each reading of a line alike. Spaces
# may fall anywhere among what stands between, and each run is its own, so a long line of
# them costs its length and no more.
NAME_BACKWARD = re.compile(rf"(?:\s*[^A-Za-z0-9\s]){{0,{APART}}}\s*([A-Za-z0-9_-]{{1,64}})")
# The value after one, measured as written in each reading: any eight characters with no
# space among them, since a password may hold a mark itself and the marks it holds count
# toward its eight. Before it, runs of under eight that hold no letter or digit are stepped
# over with the space after each (a quote, a mark, an escape, the rest of `:=` or `=>`), and
# never stepped back into, so they cost their length once. A value of several short words is
# not told from a sentence, and is not weighed.
VALUE = re.compile(r"(?:[^A-Za-z0-9\s]{0,7}\s+)*+\S{8}")
# A name's value may be given at the next equals instead, where what stands between is
# short and gives no value itself: a type of short words (password: str | None = ...). A
# colon is no such place, since a sentence under a name holds one in a link or a time.
NEXT = re.compile(r"[^:=]{1,32}=")
# A flag gives a value with no sign at all, after the space that ends it (--password ...,
# secret set DB_PASSWORD --body ...). The flag's own name counts, and the word before it as
# a name is read backward from a sign: past spaces and as many marks, so a name in quotes
# counts, one a line's end was escaped after, and a flag that stands before this one. A
# dash inside a word opens no flag (single-token ...).
FLAG = re.compile(r"(?<![A-Za-z0-9_-])--?([A-Za-z][A-Za-z0-9_-]{0,63})(\s)")
# What follows a flag is a value of the same length, as written, past runs of marks as
# before a value under a sign: a quote, an escape a line was carried over at, and a run of
# up to seven marks that opens with a dash, which a space sets off and so is no flag
# (--token -- ..., --password - ..., --token -> ...). What follows such a run is measured
# even where it is prose about the flag. What opens with a dash and is no such run, a
# word or a longer run of marks, is the next flag and not this one's value. That is asked
# of the reading the flag was found in, since a flag in code marks or in bold opens with
# its dash on the page, and of the line as written, where only the marks a page shows as
# nothing may stand before the dash: one someone escaped is no flag's, and what follows it
# is measured.
STEPPED = r"\s*(?:[^A-Za-z0-9\s]{1,7}\s+)*+"
FLAG_VALUE = re.compile(rf"{STEPPED}\S{{8}}")
NEXT_FLAG = re.compile(rf"{STEPPED}-")
NEXT_WRITTEN = re.compile(rf"{STEPPED}[*`_]*-")
# Neither escapes nor marks hold a space, so a line holds as many as written as its page
# shows, in the same order, and a place found in one reading is found in the other by them.
SPACE = re.compile(r"\s")
# The record the harness keeps of each line the person said to a session, a file a day and
# machine, and what a line of it must hold to be one: its time as the harness writes it, and
# the address a session always has.
DAY = "[0-9]{4}-[0-9]{2}-[0-9]{2}"
SAID_FILE = re.compile(rf"{DAY}-from-[A-Za-z0-9.-]{{1,120}}\.jsonl")
SAID_AT = re.compile(rf"{DAY}T[0-9]{{2}}:[0-9]{{2}}:[0-9]{{2}}(?:\.[0-9]{{3}})?Z")
SAID_TO = re.compile(r"[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}")
ADDRESS = re.compile(r"[0-9A-Z]{4,12}")
MACHINE = re.compile(r"[A-Za-z0-9][A-Za-z0-9._-]{0,63}")
# How a line the person said came: at a window, from outside it, as an answer picked from a
# list, or as a skill asked for by name. One handed to a session as it started is a brief or
# a script's prompt, which nobody typed.
SAID_BY_HAND = {"typed", "outside", "look", "skill"}
SAID_AT_A_START = "start"
# The days of it that go out, by this machine's clock, with any dated a day ahead, for a
# record written under another zone's; the files of them a pass reads, their newest, where
# one machine writes one a day; the lines of a file that go out, its newest, and of a pass; and how
# large a day's file may be to be read: a day of pasted logs is a few megabytes.
DAYS_SAID = 3
MOST_DAYS_FILES = 12
MOST_SAID = 2000
MOST_SAID_A_PASS = 6000
# The lines said to no quest that go out of a pass, its newest, each without its words.
MOST_SAID_TO_NONE = 600
MOST_OF_A_DAY = 16 * 1024 * 1024
# How many seconds into a pass a file is still read afresh and a line said still weighed, of
# the five minutes its unit gives it. The dearest line takes a thirtieth of a second and a
# document may hold thousands, so a pass is held by its clock and not by a count of them.
READS_FOR = 120.0
WEIGHS_FOR = 210.0
# How long a line of the record may be to be read as one: a paste of a whole log is under it,
# and what a longer line could hold once read is more than a pass has room for.
MOST_OF_A_SAID_LINE = 2 * 1024 * 1024
# How much of a line is gone through for what shows, where most of it shows as nothing.
MOST_GONE_THROUGH = 64 * 1024
# How many names of the folder what was said is kept in a pass goes through.
MOST_NAMES = 20_000
# What a terminal takes as an order and shows as nothing: a colour or a move of its cursor,
# a title or a link's address up to the bell or the mark that ends it, and any shorter order,
# as the choice of a set of characters that a reset opens with.
ORDER = re.compile(r"\x1b(?:\[[0-?]*[ -/]*[@-~]|\][^\x07\x1b]*(?:\x07|\x1b\\)|[ -/]*[0-~])")
MOST_OF_AN_ORDER = 256
# What sets words apart where one thing shows it and is nothing where another does: a form's
# feed, a carriage's return, the marks that part a file's records. A tab is a space to both,
# and a line's turn ends a line of a document and is a space in what was said.
PARTING = "\x0b\x0c\r\x1c\x1d\x1e\x1f\x85"
PARTING_MARK = re.compile(f"[{PARTING}]")
# Where a mark that shows as nothing stood in what is weighed, and where a code read as
# gone did; a run of the first, a run of either, and what takes both out.
GAP = "\x00"
GONE = "\x01"
GAPS = re.compile(f"{GAP}+")
TAKEN = re.compile(f"[{GAP}{GONE}]+")
UNTAKEN = {ord(GAP): None, ord(GONE): None}
# The codes a line may hold and be weighed, an order one and such a mark one, in an order or
# out of it: a word in a colour is two, and each more doubles the readings a line is weighed in.
MOST_ORDERS = 2
NO_QUEST = "it was said to a session with no hypha"
NOT_LISTED = "its hypha has ended or is not listed"
AT_HOME = "its hypha keeps its documents home"
WITHHELD = "it holds something shaped like a secret"
UNSEEN = "it shows as nothing for longer than a line is gone through"
ORDERED = (
    f"it holds more of a terminal's control codes than the {MOST_ORDERS} a line is weighed with"
)
NO_PLAIN_FILE = "it is no plain file"
NO_FOLDER = "it is no folder of its own"
NO_QUESTS = "it holds no hypha now, and a list of none would take the place of the last"
BUSY = "another pass is writing it"
NOT_KEPT = "what this pass read can't be kept, so the next reads it again"
FAILED_UNKEPT = "its list is laid, and it is failed for what it couldn't keep"
NAMED_AS_ONE = "its name holds something shaped like a secret"
TOO_MANY = f"it leaves more than {MOST_BOXES} lines open, past what a document may"
NO_TIME = "this pass had gone on too long to read it afresh, so the next takes it up"
AHEAD_TWICE = (
    "an ended hypha whose README is dated ahead of the clock, by the system too, is put no "
    "later than this pass's time, and that is not kept, since the clock is wrong now or was "
    "as the file was written; one written again under a right clock is kept as any is"
)
# How many of them a pass names: one fact about the clock, told once.
MOST_AHEAD_NAMED = 3
# Of these a pass names every one: each has a file of its own that told.
ANEW = (
    "an ended hypha is shown as ended when its README was last written, which no write "
    "of it since told, since it holds a document that the record of its end doesn't hold so"
)
BEHIND = (
    "this pass's clock reads behind the last pass's, so it takes nothing anew of what an "
    "ended hypha held where its end was kept, and one it lists as ended anew is listed "
    "so once more at its README's next write"
)
TOO_DEAR = "it alone takes over half the time a pass reads in, so none reads it until it changes"
LINES_LEFT = "this pass went on too long to weigh every line said: those not got to are left out"
TOO_STRAY = f"it holds more than {MOST_STRAY} fences that nothing closes, past what a document may"


class UnreadError(Exception):
    """A file that is there and can't be read as a document, with why."""


class LateError(UnreadError):
    """A file a pass had no time left to read afresh."""


class SettledError(UnreadError):
    """A file read whole and turned away for what it holds, as it will be while it stands."""


def secret(words: str) -> bool:
    """Say whether words hold something shaped like a secret, as written or as a page shows.

    A token and a name are each sought in both readings, one way. A value is measured as
    written in both, so a short password that holds a mark is not shortened under eight.
    """
    shown = unmarked(words)
    if SECRET.search(words) or SECRET.search(shown):
        return True
    if assigned(words, words) or flagged(words, words):
        return True
    return shown != words and (assigned(shown, words) or flagged(shown, words))


def assigned(reading: str, words: str) -> bool:
    """Say whether a reading of words names a secret where words give a value of some length."""
    backward, size = reading[::-1], len(reading)
    places = zip(GIVEN.finditer(words), GIVEN.finditer(reading), strict=True)
    for written, given in places:
        at = size - given.start()
        for back in range(WORDS_BACK):
            name = NAME_BACKWARD.match(backward, at)
            if not name:
                break
            # A word further back counts past a mark, or past spaces before an equals: the
            # rest of a longer run is none, nor is one that spaces set off before a colon.
            apart = backward[at : name.start(1)]
            if back and not apart.strip() and (not apart or words[written.start()] != "="):
                break
            start, end, at = size - name.end(1), size - name.start(1), name.end(1)
            before = reading[max(0, start - BEFORE) : start]
            # The name first: a value is measured only under a secret's name, and no such
            # name is made of what a value's measure steps over.
            if named(reading[start:end], before):
                if valued(words, written.end()):
                    return True
                break
    return False


def valued(words: str, given: int) -> bool:
    """Say whether words give a value of some length at a place, or at the next equals after."""
    if VALUE.match(words, given):
        return True
    after = NEXT.match(words, given)
    return bool(after and VALUE.match(words, after.end()))


def flagged(reading: str, words: str) -> bool:
    """Say whether a reading of words names a secret where a flag gives words a value."""
    backward, size = reading[::-1], len(reading)
    written: dict[int, int] = {}
    for flag in FLAG.finditer(reading):
        before = NAME_BACKWARD.match(backward, size - flag.start())
        word = reading[size - before.end(1) : size - before.start(1)] if before else ""
        if not NAMES.search(flag.group(1)) and not NAMES.search(word):
            continue
        spaces = (space.start() for space in SPACE.finditer(words))
        read = (space.start() for space in SPACE.finditer(reading))
        written = written or dict(zip(read, spaces, strict=True))
        at = written[flag.start(2)]
        if NEXT_FLAG.match(reading, flag.start(2)) and NEXT_WRITTEN.match(words, at):
            continue
        if FLAG_VALUE.match(words, at):
            return True
    return False


def unmarked(words: str) -> str:
    """Give words as a page shows them, with Markdown's escapes and then its marks off."""
    return MARKS.sub("", ESCAPES.sub("", words))


def named(name: str, before: str) -> bool:
    """Say whether a name is a secret's: by itself, or a bare `key` by the word before it."""
    return bool(NAMES.search(name) or (KEY.fullmatch(name) and KEYS.search(before)))


class UnwrittenError(Exception):
    """A list that isn't written, with why, leaving the last as it stands."""


def folder_itself(path: pathlib.Path) -> bool:
    """Say whether a path is a folder and no link to one."""
    try:
        return stat.S_ISDIR(path.lstat().st_mode)
    except OSError:
        return False


def front(text: str) -> tuple[list[str], int]:
    """Give the lines of a document's front matter, and the line its body starts on."""
    lines = text.split("\n")
    if not lines or lines[0].rstrip() != "---":
        return [], 0
    for at in range(1, len(lines)):
        # At the left edge alone: a rule indented inside a field's block of text closes
        # nothing, or a `documents` named under it would go unread and its quest go out.
        if lines[at].rstrip() == "---":
            return lines[1:at], at + 1
    return [], 0


def fields(head: list[str]) -> dict[str, str]:
    """Give the front matter's own fields by name: those on one line at its left edge."""
    found: dict[str, str] = {}
    for line in head:
        field = FIELD.match(line)
        if field:
            found.setdefault(field.group(1), field.group(2).strip().strip("\"'"))
    return found


def sessions(head: list[str]) -> list[Json]:
    """Give each session a quest's README names: its id, how it stands and where it ran."""
    found: dict[str, Json] = {}
    within = False
    last: Json = {}
    for line in head:
        if FIELD.match(line):
            within = line.startswith("sessions:")
            continue
        if not within:
            continue
        seat = SEAT.match(line)
        if seat:
            # An older README may name one session twice, and the last is how it stands.
            named = seat.group(1).strip("\"'")
            last = found[named] = {"id": named}
            continue
        field = SEAT_FIELD.match(line)
        if field and last:
            name = "host" if field.group(1) == "hostId" else "status"
            last.setdefault(name, field.group(2).strip("\"'"))
    return list(found.values())


def ties(head: list[str]) -> list[Json]:
    """Give each tie a hypha's README keeps to another: its cause and that hypha's id.

    A tie is the claim of the hypha that keeps it, written by the hypha tool. One of a cause
    that tool doesn't write, or to what is no hypha's id, says nothing; one said twice is
    one tie.
    """
    found: list[Json] = []
    within = False
    for line in head:
        if FIELD.match(line):
            within = line.startswith("ties:")
            continue
        if not within:
            continue
        if TIE.match(line):
            found.append({})
        field = TIE_FIELD.match(line)
        if field and found:
            found[-1].setdefault(field.group(1), field.group(2).strip("\"'"))
    said: list[Json] = []
    for tie in found:
        whole = {"cause": tie.get("cause"), "to": tie.get("to")}
        if whole["cause"] in CAUSES and QUEST.fullmatch(whole["to"] or "") and whole not in said:
            said.append(whole)
    return said[:MOST_TIES]


def put(head: list[str]) -> Json:
    """Give the cells a hypha's seal put its unticked lines to, and the message that did.

    The hypha tool keeps both in the README of a hypha it seals with lines unticked, and
    only where those lines reached a cell. A list holding a name in no shape an address
    has, or more names than a seal writes, names nobody: whoever reads this weighs each
    cell named, so a list short of one would settle lines a cell it can't see was put.
    """
    said: dict[str, str] = {}
    for line in head:
        field = PUT.match(line)
        if field:
            said.setdefault(field.group(1), field.group(2).strip().strip("\"'"))
    names = [name.strip() for name in said.get("to", "").split(",")]
    to = list(dict.fromkeys(names))
    if len(to) > MOST_PUT_TO or not all(ADDRESS.fullmatch(name) for name in to):
        return {}
    message = said.get("as", "")
    return {"to": to} | ({"as": message} if MESSAGE.fullmatch(message) else {})


def room(path: pathlib.Path, machine: str) -> tuple[list[Json], list[str]]:
    """Give the sessions a room keeps beside a README, and the README's own it took out."""
    try:
        kept = json.loads(contents(path, MOST_OF_A_ROOM))
    except UnreadError, ValueError, RecursionError:
        return [], []
    if not isinstance(kept, dict):
        return [], []
    # A file of another shape says nothing, and costs neither its quest nor the pass.
    said, took = kept.get("sessions"), kept.get("gone")
    held = [
        {"id": seat["id"], "status": seat.get("status"), "host": machine}
        for seat in (said if isinstance(said, list) else [])
        if isinstance(seat, dict) and isinstance(seat.get("id"), str)
    ]
    return held, [
        gone for gone in (took if isinstance(took, list) else []) if isinstance(gone, str)
    ]


def seats(folder: pathlib.Path, own: list[Json]) -> list[Json]:
    """Give the sessions a quest's record calls active, each room's laid over the README's.

    A room writes no session into a README it shares, and keeps its own beside it in
    `attachments/sessions-from-<machine>.json`, with the README's it took out. This is the
    record's word, which a session that died without closing leaves standing, so a reader
    proves each against the machine's own list of sessions.

    What a room took out is of the README's own entries, and never a session another room
    holds: taken in the order of the files' names, one room's list would take out another's
    live session, or not, by how the two rooms were named.
    """
    names: list[str] = []
    if folder_itself(folder / "attachments"):
        with contextlib.suppress(OSError):
            names = sorted(entry.name for entry in os.scandir(folder / "attachments"))
    held: dict[str, Json] = {}
    taken: set[str] = set()
    for name in names:
        named = ROOM.fullmatch(name)
        if not named:
            continue
        holds, gone = room(folder / "attachments" / name, named.group(1))
        out = set(gone)
        taken.update(out)
        held.update({seat["id"]: seat for seat in holds if seat["id"] not in out})
    found = {seat["id"]: seat for seat in own if seat["id"] not in taken} | held
    active = [
        {"id": seat["id"], "host": seat.get("host", "")}
        for seat in found.values()
        if seat.get("status") == "active"
        and SESSION.fullmatch(seat["id"])
        and PLAIN.fullmatch(seat.get("host") or "nowhere")
        and not secret(seat["id"])
        and not secret(seat.get("host") or "")
    ]
    return active[:MOST_SEATS]


def raw(path: pathlib.Path, most: int) -> bytes:
    """Read a plain file of no more than so much, following no link and waiting on no pipe."""
    try:
        opened = os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK)
    except OSError as why:
        raise UnreadError(why.strerror or str(why)) from why
    found = os.fstat(opened)
    refused = ""
    if not stat.S_ISREG(found.st_mode):
        # A folder among them, which the wrapping below would refuse in words of its own.
        refused = NO_PLAIN_FILE
    elif found.st_size > most:
        refused = f"it is {found.st_size} bytes, past the {most} a document may be"
    if refused:
        os.close(opened)
        raise UnreadError(refused)
    with os.fdopen(opened, "rb") as file:
        try:
            return file.read(most + 1)
        except OSError as why:
            raise UnreadError(why.strerror or str(why)) from why


def contents(path: pathlib.Path, most: int) -> str:
    """Read such a file as text, with the mark for what can't be read where it is none."""
    return raw(path, most).decode("utf-8", errors="replace")


def code_at(words: str, at: int) -> str:
    """Give the code words hold at a place: an order whole, a mark that may set words apart."""
    if words[at] == "\x1b":
        order = ORDER.match(words, at, min(at + MOST_OF_AN_ORDER, MOST_GONE_THROUGH))
        return order.group() if order else ""
    return words[at] if words[at] in PARTING else ""


def in_parts(words: str, most: int) -> tuple[list[tuple[str, ...]], str]:
    """Give what shows of words in turn, each part in every reading of it, or why none goes.

    Words that show as nothing for longer than a pass goes through are withheld, since what
    follows is unweighed, and an order is taken whole only inside that. So are words that
    hold more codes than a line is weighed with. Where a mark that shows as nothing stood,
    and is no code, a part holds a gap.
    """
    parts: list[tuple[str, ...]] = []
    run: list[str] = []
    plain = codes = at = 0
    while at < len(words) and plain < most + WEIGHED:
        if at >= MOST_GONE_THROUGH:
            return [], UNSEEN
        mark = words[at]
        code = code_at(words, at)
        if code:
            codes += code.startswith("\x1b") + len(PARTING_MARK.findall(code))
            if codes > MOST_ORDERS:
                return [], ORDERED
            parts += [("".join(run),), readings(code)]
            run = []
        else:
            shows = mark == "\t" or unicodedata.category(mark) not in {"Cc", "Cf"}
            run.append(GAP if not shows else " " if mark == "\t" else mark)
            plain += shows
        at += len(code) or 1
    return [*parts, ("".join(run),)], ""


def readings(code: str) -> tuple[str, ...]:
    """Give what a code may show as: gone first, as a terminal shows an order, then its marks.

    A mark that may set words apart is a space in one reading and nothing in another,
    whether it stands alone or inside an order.
    """
    runs = [unsteered(run) for run in PARTING_MARK.split(code)]
    kept = (
        "".join(run + space for run, space in zip(runs, (*between, ""), strict=True))
        for between in itertools.product(("", " "), repeat=len(runs) - 1)
    )
    return (GONE, *filter(None, kept))


def unsteered(marks: str) -> str:
    """Give an order's marks as a page shows them: a tab a space, what shows as nothing gone."""
    return "".join(
        " " if mark == "\t" else mark
        for mark in marks
        if mark == "\t" or unicodedata.category(mark) not in {"Cc", "Cf"}
    )


def weighed(words: str, most: int) -> tuple[str, str]:
    """Give what shows of words, as far as their cut and a little past it, or why to withhold.

    What shows as nothing is taken out first, a terminal's order whole, so a secret split by
    such a mark or standing against one is weighed as it would go out: joined, and as far
    past the cut as any other is. What reads as an order is none to a page, which shows its
    marks as words, and a mark that is nothing to one is a space to another, so words are
    weighed in every reading, each code gone or kept, and withheld if any holds a secret:
    one order may take a secret's first letter with it where another hides the rest, and a
    form's feed may join a secret to the word before it. So may anything taken out, a mark
    that shows as nothing or a code, so what goes out is weighed again in each way that
    `parted` sets it apart. Each reading is weighed by shape, as any words are, so a token
    that an order's own last mark stands against is none in it, as is one typed against the
    word before it.
    """
    parts, why = in_parts(words, most)
    if why:
        return "", why
    each = map("".join, itertools.product(*parts))
    first = next(each)
    plain = first.translate(UNTAKEN)
    rest = (reading.translate(UNTAKEN) for reading in each)
    if secret(plain) or any(map(secret, parted(first) - {plain})) or any(map(secret, rest)):
        return "", WITHHELD
    return plain, ""


def parted(first: str) -> set[str]:
    """Give what goes out with a space where something taken out of it may have stood for one.

    Three ways: where each run of marks that show as nothing stood, the codes gone; where
    one code stood, each in its turn, all else gone, so a token that one code joins to a word
    is whole though a mark or another code splits it; and where each run of either stood.
    """
    runs = first.replace(GAP, "").split(GONE)
    alone = {f"{''.join(runs[:at])} {''.join(runs[at:])}" for at in range(1, len(runs))}
    return alone | {GAPS.sub(" ", first.replace(GONE, "")), TAKEN.sub(" ", first)}


def shown(words: str, most: int) -> tuple[str, str]:
    """Give words as they may go out, cut to their most, or none and why they were withheld."""
    plain, withheld = weighed(words, most)
    return plain[:most], withheld


def title(lines: list[str], body: int) -> str:
    """Give a document's first heading."""
    for line in lines[body:]:
        if line.startswith("# "):
            return line[2:].strip()
    return ""


def carried(first: str, lines: list[str], after: int) -> str:
    """Give a box's words whole: its own line's and those of the lines after that carry it on."""
    said = [first.strip()]
    for at in range(after, len(lines)):
        more = lines[at]
        if not more.strip() or BULLET.match(more) or more.startswith("#") or FENCE.match(more):
            break
        said.append(more.strip())
    return " ".join(said)


def opens(line: str) -> tuple[str, int] | None:
    """Give the mark and length of the fence a line opens, or None where it opens none.

    A line of prose that starts with code in backticks holds another backtick, and is no fence.
    """
    fence = FENCE.match(line)
    if not fence or (fence.group(1)[0] == "`" and "`" in fence.group(2)):
        return None
    return fence.group(1)[0], len(fence.group(1))


def closes(line: str, mark: str, length: int) -> bool:
    """Say whether a line closes a fence: its own mark, as long at least, and no word after."""
    fence = FENCE.match(line)
    return bool(
        fence
        and fence.group(1)[0] == mark
        and len(fence.group(1)) >= length
        and not fence.group(2).strip()
    )


def fenced(lines: list[str], body: int) -> bytearray:
    """Mark the lines of a document that sit in a fenced block, its fences among them.

    A fence closes only at its own mark, as long at least, with no word after it, so a stray
    mark of another kind above a block pairs with nothing. A fence nothing closes fences
    nothing: hiding the rest of a plan behind one stray mark would lose the work under it,
    where listing an example costs a line. A document of more such fences than a person
    writes is turned away, and said.
    """
    inside = bytearray(len(lines))
    # The lines that hold a fence's mark at all: a search for a close walks these alone, and
    # not every line of a long document.
    marked = [at for at in range(body, len(lines)) if FENCE.match(lines[at])]
    # The shortest fence of each mark that nothing closes from here on: one as long or longer
    # is closed by nothing either, so a plan of stray marks is read once and not once a mark.
    unclosed: dict[str, int] = {}
    stray = 0
    nth = 0
    while nth < len(marked):
        at = marked[nth]
        opened = opens(lines[at])
        if opened and opened[1] < unclosed.get(opened[0], sys.maxsize):
            later = range(nth + 1, len(marked))
            end = next((to for to in later if closes(lines[marked[to]], *opened)), None)
            if end is None:
                if stray == MOST_STRAY:
                    raise SettledError(TOO_STRAY)
                stray += 1
                unclosed[opened[0]] = opened[1]
            else:
                inside[at : marked[end] + 1] = b"\x01" * (marked[end] + 1 - at)
                nth = end
        nth += 1
    return inside


class Clock:
    """How long a pass has gone on, against how long it reads afresh and weighs what was said."""

    def __init__(self, reads_for: float, weighs_for: float) -> None:
        """Start as the pass does."""
        self.began = monotonic()
        self.reads_for = reads_for
        self.weighs_for = weighs_for
        self.left_lines = False

    def gone(self) -> float:
        """Give how many seconds the pass has gone on."""
        return monotonic() - self.began

    def reads(self) -> bool:
        """Say whether a pass still reads a file afresh."""
        return self.gone() < self.reads_for

    def still(self) -> None:
        """Fail where a pass no longer reads a file afresh."""
        if not self.reads():
            raise LateError(NO_TIME)

    def shown(self, words: str, most: int) -> tuple[str, str]:
        """Give words of a file read afresh as `shown` does, while a pass still reads one."""
        self.still()
        return shown(words, most)

    def dear(self, began: float) -> bool:
        """Say whether a file begun so far into a pass, and left at its time, is dear alone.

        One begun in the first half of the time had over half of it to itself. One begun
        later may have been left for what came before it, and the next pass tells.
        """
        return began < self.reads_for / 2

    def weighs(self) -> bool:
        """Say whether a pass still weighs a line said, and remember one it turned away."""
        if self.gone() < self.weighs_for:
            return True
        self.left_lines = True
        return False


def open_lines(lines: list[str], body: int, clock: Clock) -> list[Json]:
    """Give each unticked box of a document, with the lines carrying it on and its heading.

    A box inside a fenced block is an example of one, and is no work left open.
    """
    found: list[Json] = []
    heading = ""
    inside = fenced(lines, body)
    for at in range(body, len(lines)):
        line = lines[at]
        if inside[at]:
            continue
        if line.startswith("## "):
            # A line that ends as some machines end one holds no code for it.
            heading, _ = clock.shown(line[3:].removesuffix("\r"), MOST)
            heading = re.sub(r"[^\w &]", "", heading).strip()[:MOST_OF_A_TITLE]
        box = BOX.match(line)
        if not box:
            continue
        if len(found) == MOST_BOXES:
            raise SettledError(TOO_MANY)
        whole = carried(box.group(1), lines, at + 1)
        words, withheld = clock.shown(whole, MOST)
        item: Json = {"line": at + 1, "heading": heading}
        if withheld:
            item["withheld"] = withheld
        else:
            item["text"] = words
            if len(whole) > MOST:
                item["cut"] = True
        found.append(item)
    return found


def read(path: pathlib.Path, clock: Clock) -> Json:
    """Read what one document says of itself and leaves open, while the pass still reads one."""
    # Asked before the file is opened: a late pass may meet any number of them. Its title
    # is one line more, and its headings and boxes ask again, each as it is weighed.
    clock.still()
    whole = contents(path, MOST_READ)
    head, body = front(whole)
    lines = whole.split("\n")
    named = fields(head)
    heading, withheld = shown(title(lines, body), MOST_OF_A_TITLE)
    return {
        "fields": {
            name: named[name]
            for name in ("kind", "parent", "status", "priority", "rank", "updated", "stage")
            if PLAIN.fullmatch(named.get(name, "")) and not secret(named[name])
        },
        # `documents` named at all, however spelled, or no field to say there is none.
        "home": any(KEPT_HOME.search(line) for line in head) or not named,
        "torn": not named,
        "title": heading,
        "title_withheld": withheld,
        "sessions": sessions(head) if path.name == "README.md" else [],
        "ties": ties(head) if path.name == "README.md" else [],
        "put": put(head) if path.name == "README.md" else {},
        "items": open_lines(lines, body, clock),
    }


class Seen:
    """What each file held when last read, kept so a file that hasn't moved isn't read again."""

    def __init__(self, path: pathlib.Path | None, clock: Clock) -> None:
        """Take what the last pass kept, where this same program wrote it and it can be read."""
        self.path = path
        self.clock = clock
        self.was: Json = {}
        self.now: Json = {}
        # When each ended quest ended, by its folder, with the day its README named then,
        # what it said, its times, what the quest held as a pass last took that and when
        # that pass ran: a time and a day at the least, whatever program kept them.
        self.ended_was: dict[str, Json] = {}
        self.ended_now: dict[str, Json] = {}
        # When the last pass that kept a record ran, by its clock and whatever program
        # kept that: this one is behind the last where the clock was set back between them.
        self.last: float | None = None
        self.behind = False
        # The ended quests whose README the system dates ahead of this pass's clock too.
        self.ahead: list[tuple[str, float]] = []
        # Those whose end this pass let go with their README as it was, each with what told.
        self.anew: list[str] = []
        self.read_now = 0
        self.unkept = ""
        # What it kept is what this program made of each file, so another program's is no use.
        self.program = hashlib.sha256(pathlib.Path(__file__).read_bytes()).hexdigest()
        text = ""
        if path is not None:
            with contextlib.suppress(OSError, ValueError):
                text = path.read_text(encoding="utf-8")
        # When this pass runs, taken once the record is read: one a pass beside this one
        # kept before then is behind this pass, and no clock was set back for that.
        self.ran = dt.datetime.now(dt.UTC).timestamp()
        last: float | None = None
        with contextlib.suppress(ValueError, RecursionError):
            kept = json.loads(text)
            last = moment(kept.get("at")) if isinstance(kept, dict) else None
            files = kept.get("files") if isinstance(kept, dict) else None
            if isinstance(files, dict) and kept.get("program") == self.program:
                self.was = files
            ended = kept.get("ended") if isinstance(kept, dict) else None
            for name, end in ended.items() if isinstance(ended, dict) else ():
                if (found := kept_end(end)) is not None:
                    self.ended_was[name] = found
        # A time no calendar holds is none a pass ran at. That is asked apart from the
        # record's reading, so a time that can't be read as one costs nothing else kept.
        self.last = last if last is not None and instant(last) else None
        self.behind = self.last is not None and self.ran < self.last

    def of(self, path: pathlib.Path) -> Json | None:
        """Give what a file holds, and its time, or None where there is no such file.

        It is read only where its size, its times or the file itself moved: ticking a box
        leaves its size as it was. A file named like a secret is not read: its name would go out.
        Nor is one that moved read by a pass that has gone on too long, nor one a pass found
        too dear as it stands.
        """
        if secret(path.name):
            raise UnreadError(NAMED_AS_ONE)
        try:
            found = path.lstat()
        except FileNotFoundError:
            return None
        except OSError as why:
            raise UnreadError(why.strerror or str(why)) from why
        mark = [found.st_size, found.st_mtime_ns, found.st_ctime_ns, found.st_ino]
        kept = self.was.get(str(path))
        if isinstance(kept, dict) and kept.get("mark") == mark and "holds" in kept:
            self.now[str(path)] = kept
            return {**kept["holds"], "moved": found.st_mtime, "changed": found.st_ctime}
        holds = self.afresh(path, mark, kept)
        self.read_now += 1
        self.now[str(path)] = {"mark": mark, "holds": holds}
        return {**holds, "moved": found.st_mtime, "changed": found.st_ctime}

    def afresh(self, path: pathlib.Path, mark: list[int], kept: object) -> Json:
        """Read a file that moved, where the pass has the time and the file isn't settled.

        One turned away as it stands, for the time it alone takes or for what it holds, is
        kept as that beside its mark, and not opened again until it moves.
        """
        why = kept.get("refused") if isinstance(kept, dict) and kept.get("mark") == mark else None
        if isinstance(why, str):
            raise UnreadError(why)
        began = self.clock.gone()
        try:
            return read(path, self.clock)
        except LateError:
            if not self.clock.dear(began):
                raise
            why = TOO_DEAR
        except SettledError as told:
            why = str(told)
        self.now[str(path)] = {"mark": mark, "refused": why}
        raise UnreadError(why)

    def was_open(self, folder: pathlib.Path) -> bool:
        """Say whether the last pass read a quest's README as one of a quest not ended."""
        last = self.was.get(str(folder / "README.md"))
        holds = last.get("holds") if isinstance(last, dict) else None
        named = holds.get("fields") if isinstance(holds, dict) else None
        return isinstance(named, dict) and named.get("status") not in ENDED

    def ended(self, folder: pathlib.Path, readme: Json) -> float:
        """Give when a quest ended, as near as the passes can tell, and keep it for the next.

        It is the earliest of what bounds its end: its README's last write, or where that
        is dated ahead of the clock, when the system last changed the file; and what an
        earlier pass put it at, where that stands. The day the README names bounds it too
        where no kept end stands, unless the last pass saw the quest open, and where one
        stands that was kept under another day. Where the system's time is ahead of the
        clock as well, the pass's own time stands for this pass and is kept by none. What
        the quest held is kept with its end. It is taken anew where no end was kept,
        listed or not: no time tells a document written after such an end from one a copy
        or a restore laid. It is taken anew where this pass lists the quest as ended anew
        too, unless the pass runs under a clock behind the last pass's: what such a pass
        lists, no pass after may. That is the first pass to keep a record after a clock
        is set back and no other, since a pass that keeps one keeps its own time for the
        next. Otherwise what was kept is: an end let go to where no pass lists it is
        weighed by what the quest held before.
        """
        now = self.ran
        day = readme["fields"].get("updated", "")
        times = [readme["moved"], readme["changed"]]
        wrote: float = readme["moved"]
        if wrote > now:
            wrote = readme["changed"]
        at = min(wrote, now)
        end = {"day": day, "said": spoken(readme), "seen": now, "wrote": times}
        kept = self.ended_was.get(str(folder))
        stood, had = False, None
        if kept is not None:
            stood, had = self.stands(folder, kept, end, min(at, day_over(day)))
        if kept is not None and stood:
            at = min(at, kept["at"])
            if kept["day"] != day:
                at = min(at, day_over(day))
        elif not self.was_open(folder):
            at = min(at, day_over(day))
        if kept is None or (not stood and at >= now - LEFT_FOR and not self.behind):
            end["holds"] = holdings(folder)
        else:
            end["seen"], end["holds"] = kept["seen"], had
        if wrote <= now:
            self.ended_now[str(folder)] = {"at": at} | end
        else:
            self.ahead.append((folder.name, wrote))
        return at

    def stands(
        self, folder: pathlib.Path, kept: Json, end: Json, unkept: float
    ) -> tuple[bool, Json | None]:
        """Say whether an end a pass kept stands, and give what its quest held to keep on.

        It does where the README says what it said as the end was kept, and the quest
        holds no document but as it held it then. A README that is the file it was says
        what it said, and its end stands unweighed where letting it go would show
        nothing: where it is no earlier than the end the README would be given with
        nothing kept, and where that end is past the three weeks. An end kept with no
        word of what the README said stands only while the README names the day it was
        kept under. One kept with nothing of what the quest held, as an earlier program
        kept it, is weighed once by when that program's pass ran: what that time can say
        the quest held then is given to keep, all of it where nothing changed since and
        none of it where the time is ahead of this pass's, so what it can't say is found
        here where letting go shows it, and at the next README written where not.
        """
        same = kept["wrote"] == end["wrote"]
        had = kept["holds"]
        if not same and not kept["said"]:
            return bool(kept["day"] == end["day"]), had
        if not same and kept["said"] != end["said"]:
            return False, had
        idle = same and (kept["at"] >= unkept or unkept < end["seen"] - LEFT_FOR)
        if idle and had is not None:
            return True, had
        has = holdings(folder)
        if had is None:
            ahead = kept["seen"] > end["seen"]
            had = {} if ahead else vouched(folder, has, kept["seen"])
        new = changed(had, has)
        if not new or idle:
            return True, had
        if same:
            self.anew.append(f"{folder.name} for {new[0]}")
        return False, had

    def tell(self) -> None:
        """Say once what a pass found of ended quests that a reader of its list can't tell.

        Which READMEs the system dates ahead of the clock too, the first few of them. One
        written while the pass ran is ahead of when it began and of nothing else, so the
        clock is read again: such a quest is kept by the next pass, and nothing is wrong.
        And which ends were let go with their README as it was, each with the file that
        told. And that the pass runs behind the last by the clock, with both times.
        """
        if self.behind and self.last is not None:
            times = f"this pass at {instant(self.ran)}, the last at {instant(self.last)}"
            print(f"open-quests: {BEHIND}: {times}", file=sys.stderr)
        late = dt.datetime.now(dt.UTC).timestamp()
        ahead = [name for name, wrote in self.ahead if wrote > late]
        for why, names, most in ((AHEAD_TWICE, ahead, MOST_AHEAD_NAMED), (ANEW, self.anew, None)):
            if names:
                more = " and others" if len(names[:most]) < len(names) else ""
                first = ", ".join(names[:most]) + more
                print(f"open-quests: {why}: {len(names)} of them, {first}", file=sys.stderr)

    def goes_on(self, folder: pathlib.Path) -> None:
        """Let go of when a quest ended, as it is open: one that ends again ends then."""
        self.ended_was.pop(str(folder), None)

    def keep(self) -> None:
        """Write down what this pass read, for the next, where the account alone reads it.

        A pass doesn't read every file: not the documents of a quest whose README it
        couldn't read or that ended long ago, of which it asks at most when each was last
        changed, nor a file settled as it stands.
        What the last pass kept of one stays kept while the file is there, and is used
        only where the file stands as it did; when a quest ended stays kept the same way,
        while its folder is there and no pass reads it as open. A pass that asked after no
        file, as one
        whose quests have gone astray, leaves what was kept as it is. One that can't
        write it down says so and lays its list all the same, and is failed once that is
        laid: with nothing kept a pass reads no further than the last did, and a record
        that takes no writing is better seen before the hour something moves.
        """
        if self.path is None or not self.now:
            return
        last = {
            name: kept for name, kept in self.was.items() if name not in self.now and there(name)
        }
        ended = {
            name: end
            for name, end in self.ended_was.items()
            if name not in self.ended_now and there(name)
        }
        kept = {
            "program": self.program,
            "files": last | self.now,
            "ended": ended | self.ended_now,
            "at": self.ran,
        }
        try:
            self.path.parent.mkdir(parents=True, exist_ok=True, mode=0o700)
            lay(self.path, json.dumps(kept).encode(), 0o600)
        except OSError as why:
            print(f"open-quests: {NOT_KEPT}: {self.path}: {why}", file=sys.stderr)
            # Where the system was stopped, which may be the folder and not the record,
            # and its few words for why.
            at = why.filename2 or why.filename or self.path
            self.unkept = f"{at}: {why.strerror or str(why)}"


def there(name: str) -> bool:
    """Say whether a file is there still: one that can't be asked after may be."""
    try:
        os.lstat(name)
    except FileNotFoundError, NotADirectoryError, ValueError:
        # A name no file can have, as a damaged record may hold, is the name of none.
        return False
    except OSError:
        return True
    return True


def sent() -> None:
    """Send out what the pass has said so far, so that what it says next is its last word.

    Where there is nowhere to send it, there is nothing to send. Where it can't be sent
    it is let go: sent again as the program ends, its failure would be said after the
    last word, and would end the pass as something other than what it was.
    """
    if not sys.stdout:
        return
    try:
        sys.stdout.flush()
    except OSError:
        with pathlib.Path(os.devnull).open("wb") as nowhere:
            os.dup2(nowhere.fileno(), sys.stdout.fileno())


def lay(path: pathlib.Path, holds: bytes, mode: int = 0o644) -> None:
    """Write a file whole or not at all, through a file of this pass's own and no link."""
    new = path.with_name(f".{path.name}.{os.getpid()}.new")
    with contextlib.suppress(FileNotFoundError):
        new.unlink()
    opened = os.open(new, os.O_WRONLY | os.O_CREAT | os.O_EXCL | os.O_NOFOLLOW, mode)
    try:
        with os.fdopen(opened, "wb") as file:
            file.write(holds)
        new.replace(path)
    except BaseException:
        # A write that failed leaves no half of itself for the next hour, or for a sender.
        with contextlib.suppress(OSError):
            new.unlink()
        raise


def stamp(seconds: float) -> str:
    """Write a time to the minute, in UTC, or nothing for a time no calendar holds."""
    try:
        at = dt.datetime.fromtimestamp(seconds, dt.UTC)
    except ValueError, OverflowError, OSError:
        return ""
    return at.strftime("%Y-%m-%dT%H:%MZ")


def instant(seconds: float) -> str:
    """Write a time to the second, in UTC, or nothing for a time no calendar holds."""
    try:
        at = dt.datetime.fromtimestamp(seconds, dt.UTC)
    except ValueError, OverflowError, OSError:
        return ""
    return at.strftime("%Y-%m-%dT%H:%M:%SZ")


def moment(kept: object) -> float | None:
    """Give a time a record holds where it is one, or nothing."""
    if isinstance(kept, bool) or not isinstance(kept, int | float):
        return None
    try:
        at = float(kept)
    except OverflowError:
        # A whole number larger than any time: a damaged record's, and no time.
        return None
    return at if math.isfinite(at) else None


def kept_end(kept: object) -> Json | None:
    """Give what a record holds of a quest's end where it is a time and a day, or nothing.

    With them go what its README said then, its times, what the quest held and when the
    pass that last took that ran: a pass that lets an end go to where it lists nothing
    carries both on. A record that holds none of them gives words no README says, times
    no file has, the end itself for when that pass ran, and nothing for what the quest
    held.
    """
    if not isinstance(kept, dict):
        return None
    at, day, said = moment(kept.get("at")), kept.get("day"), kept.get("said")
    if at is None or not isinstance(day, str):
        return None
    seen = moment(kept.get("seen"))
    return {
        "at": at,
        "day": day,
        "said": said if isinstance(said, str) else "",
        "seen": at if seen is None else seen,
        "wrote": kept_times(kept.get("wrote")),
        "holds": kept_holds(kept.get("holds")),
    }


def kept_holds(holds: object) -> Json | None:
    """Give what a record holds of a quest's documents, each a time or none, or nothing."""
    if not isinstance(holds, dict):
        return None
    found: Json = {}
    for name, at in holds.items():
        found[name] = None if at is None else moment(at)
        if at is not None and found[name] is None:
            return None
    return found


def kept_times(wrote: object) -> list[float]:
    """Give the two times a record holds of a README where it holds two, or none."""
    match wrote:
        case [moved, changed]:
            first, second = moment(moved), moment(changed)
            if first is not None and second is not None:
                return [first, second]
    return []


def spoken(readme: Json) -> str:
    """Give a mark of what a README says of what its quest left: how it ended and its lines.

    Its day, who sits on the quest and where it stands among the others are no word of
    that. A line is told by its words and not by where it stands: those who sit on a quest
    are named above its lines, each on lines of its own.
    """
    rest = [readme[name] for name in ("home", "torn", "title", "title_withheld")]
    left = [
        {name: told for name, told in item.items() if name != "line"} for item in readme["items"]
    ]
    says = [readme["fields"].get("status"), *rest, left]
    return hashlib.sha256(json.dumps(says, sort_keys=True).encode()).hexdigest()


def changed_at(path: pathlib.Path) -> float | None:
    """Give when the system last changed a file, a time nobody sets, or none it can't say."""
    try:
        return path.lstat().st_ctime
    except OSError:
        return None


def holdings(folder: pathlib.Path) -> Json:
    """Give what a quest holds that a pass would list, each with when it last changed.

    Each document by its name under the quest, and each folder of them that can't be
    listed, which may hold any. What a pass turns away by its name or its kind it lists
    no line of, and is none. A document that can't be asked after goes by when its
    folder changed: nothing is written in a folder that can't be searched until it is
    opened, which changes it, as shutting it again does. Every end kept is weighed by
    these names: a program that takes another folder or another name for a document,
    or spells one otherwise, shows each ended quest that holds such a one once more.
    """
    found, _, unlisted = documents(folder)
    holds: Json = {str(path.relative_to(folder)): changed_at(path) for path in unlisted}
    for path in found:
        at = changed_at(path)
        holds[str(path.relative_to(folder))] = changed_at(path.parent) if at is None else at
    return holds


def changed(had: Json, has: Json) -> list[str]:
    """Give the documents a quest holds that it didn't hold, or not as they are."""
    return [str(name) for name, at in has.items() if name not in had or had[name] != at]


def vouched(folder: pathlib.Path, has: Json, since: float) -> Json:
    """Give what of a quest's documents a time alone can say the quest held then.

    Where nothing was kept of what a quest held, a document tells by when the system
    last changed it, and by when it changed the folder the document is in, which moves
    as one is put in it whatever times that one bears. A folder moves as a document is
    taken out too, and as a file that is none is put in, so by a time alone each of
    those counts for every document of the folder, where an end kept with what the
    quest held counts neither: looser, and towards showing. Not wholly so. The time an
    earlier program kept is its pass that first kept the end or last let it go, listed
    or not, so a plan written before such a pass that no pass listed is taken as held:
    what that program spent stays spent. And a time kept under a clock ahead vouches,
    once the clock has passed it, for a document written before the clock did.
    """

    def after(at: float | None) -> bool:
        return at is None or at > since

    folders = {name.partition("/")[0] for name in has if "/" in name}
    moved = {name for name in folders if after(changed_at(folder / name))}
    return {
        name: at
        for name, at in has.items()
        if not after(at) and name.partition("/")[0] not in moved
    }


def day_over(day: str) -> float:
    """Give when a day the harness names is over everywhere, or no time where it names none."""
    try:
        named = dt.date.fromisoformat(day)
        opens = dt.datetime(named.year, named.month, named.day, tzinfo=dt.UTC)
        return opens.timestamp() + DAY_OVER
    except ValueError, OverflowError:
        return math.inf


def journeyed(folder: pathlib.Path) -> float:
    """Give when a quest's Journey was last written, or 0 where it has none."""
    moved = 0.0
    with contextlib.suppress(OSError):
        moved = (folder / "JOURNEY.md").lstat().st_mtime
    days = folder / "attachments" / "journey"
    if folder_itself(folder / "attachments") and folder_itself(days):
        with contextlib.suppress(OSError):
            for entry in os.scandir(days):
                moved = max(moved, entry.stat(follow_symlinks=False).st_mtime)
    return moved


def documents(folder: pathlib.Path) -> tuple[list[pathlib.Path], int, list[pathlib.Path]]:
    """Give a quest's documents: the files of its plans, research, briefs and reports.

    With them goes how many it turned away: a folder of them that is a link (another quest's
    documents, or anything else it can read) or can't be listed, and each `.md` there that is
    no plain file or goes by no document's name. Each may leave work open that isn't listed.
    Last go the folders of them that couldn't be listed, which may yet hold any.
    """
    found: list[pathlib.Path] = []
    astray = 0
    unlisted: list[pathlib.Path] = []
    for name in FOLDERS:
        if not os.path.lexists(folder / name):
            continue
        if not folder_itself(folder / name):
            astray += 1
            continue
        try:
            entries = list(os.scandir(folder / name))
        except OSError:
            astray += 1
            unlisted.append(folder / name)
            continue
        for entry in entries:
            if DOCUMENT.fullmatch(entry.name) and entry.is_file(follow_symlinks=False):
                found.append(pathlib.Path(entry.path))
            elif entry.name.lower().endswith(".md"):
                astray += 1
    return sorted(found), astray, unlisted


def left_open(
    folder: pathlib.Path, seen: Seen, *, over: bool = False
) -> tuple[list[Json], int, int, float]:
    """Give a quest's documents that leave lines open, and when the newest of them moved.

    With them go how many lines its ended documents leave, and how many it couldn't read. Of
    a quest that is over, an ended document's lines are listed as any other's: its end ended
    them all, and what any of them left is what the quest left.
    """
    listed: list[Json] = []
    ended = 0
    moved = 0.0
    found, unread, _ = documents(folder)
    if unread:
        said = f"{unread} of its documents are no plain file under a document's name"
        print(f"open-quests: {folder.name}: {said}, and are not counted", file=sys.stderr)
    for path in found:
        try:
            holds = seen.of(path)
        except UnreadError as why:
            print(f"open-quests: {path} is not counted: {why}", file=sys.stderr)
            unread += 1
            continue
        if holds is None:
            continue
        moved = max(moved, holds["moved"])
        stage = holds["fields"].get("stage", "")
        if stage in ENDED and not over:
            ended += len(holds["items"])
        elif holds["items"]:
            name = f"{path.parent.name}/{path.name}"
            listed.append({"name": name, "stage": stage, "items": holds["items"]})
    return listed, ended, unread, moved


def quest(folder: pathlib.Path, seen: Seen, readme: Json, ended: str | None = None) -> Json:
    """Give one quest's line from its README as read: an open one's, or one's that ended.

    Its id is its folder's name: the folder is the fact, and an `id` in its README a claim.
    A quest given when it ended is marked as ended, and its line says when and what it left
    unticked, in its ended documents too; it names no session, since none works on it.
    """
    said = readme["fields"]
    over = ended is not None
    line: Json = {"id": folder.name} | ({"ended": True} if over else {})
    line.update(
        {
            name: said[name]
            for name in ("kind", "status", "priority", "parent", "rank", "updated")
            if name in said
        }
    )
    listed, at_an_end, unread, moved = left_open(folder, seen, over=over)
    if readme["items"]:
        listed.insert(0, {"name": "README.md", "stage": "readme", "items": readme["items"]})
    # An ended quest moved when it ended: a note laid beside it since is no work on it.
    line["moved"] = ended if over else stamp(max(moved, readme["moved"], journeyed(folder)))
    line["open"] = sum(len(document["items"]) for document in listed)
    if unread:
        line["unread_documents"] = unread
    if at_an_end:
        line["left_at_an_end"] = at_an_end
    if not over and readme.get("ties"):
        # Said of one kept home too: a tie is another hypha's id, as its parent is.
        line["ties"] = readme["ties"]
    if over and readme.get("put"):
        # Said of one that ended alone: one grown again keeps the keys of its last seal.
        line["put"] = readme["put"]
    if readme["home"]:
        # Its documents stay home: no title and no line, only how much it leaves open.
        return {**line, "home": True} | ({"torn": True} if readme["torn"] else {})
    line["title"] = readme["title"]
    if readme["title_withheld"]:
        line["title_withheld"] = readme["title_withheld"]
    if not over:
        line["seats"] = seats(folder, readme["sessions"])
    line["documents"] = listed
    return line


def encoded(line: Json) -> bytes:
    """Write a quest's line as a part holds it."""
    return json.dumps(line, ensure_ascii=False, separators=(",", ":")).encode()


def fitted(line: Json) -> bytes:
    """Give a quest's line no larger than a part: the lines that fit, and a count of the rest."""
    whole = encoded(line)
    if len(whole) <= PART:
        return whole
    kept: list[Json] = []
    listed = 0
    room = PART - len(encoded({**line, "documents": [], "unlisted": line["open"]}))
    for document in line["documents"]:
        room -= len(encoded({**document, "items": []})) + 1
        if room < 0:
            break
        kept.append({**document, "items": []})
        for item in document["items"]:
            room -= len(encoded(item)) + 1
            if room < 0:
                break
            kept[-1]["items"].append(item)
            listed += 1
        if room < 0:
            break
    return encoded({**line, "documents": kept, "unlisted": line["open"] - listed})


def parts(lines: list[bytes]) -> list[list[bytes]]:
    """Split the quests' lines into parts, each as large as a part may be and no larger."""
    found: list[list[bytes]] = [[]]
    size = 0
    for line in lines:
        if found[-1] and size + len(line) + 2 > PART:
            found.append([])
            size = 0
        found[-1].append(line)
        size += len(line) + 2
    return found


def standing(into: pathlib.Path) -> Json:
    """Give the index that stands in a folder, or nothing where none can be read as one."""
    try:
        index = json.loads(contents(into / INDEX, MOST_OF_A_ROOM))
    except UnreadError, ValueError, RecursionError:
        return {}
    return index if isinstance(index, dict) else {}


def letter(into: pathlib.Path) -> str:
    """Give the letter the standing index's parts don't go by, for this pass's to go by."""
    named = standing(into).get("parts")
    names = [
        part.get("name")
        for part in (named if isinstance(named, list) else [])
        if isinstance(part, dict)
    ]
    taken = any(isinstance(name, str) and name.startswith("open-quests-a-") for name in names)
    return "b" if taken else "a"


def every(quests: pathlib.Path, seen: Seen) -> Read:
    """Read every quest: the lines of the open, and the ids of the ended and of the unread.

    With them go the lines of those that ended lately, the last to end first. Their
    documents are read after every open quest's: a pass short of time is short of what
    ended quests left before it is short of open work.
    """
    found: list[Json] = []
    ended: list[str] = []
    unread: list[str] = []
    left: list[Json] = []
    lately: list[tuple[str, str, Json]] = []
    now = seen.ran
    with os.scandir(quests) as entries:
        folders = sorted(
            entry.name
            for entry in entries
            if QUEST.fullmatch(entry.name) and entry.is_dir(follow_symlinks=False)
        )
    for name in folders:
        try:
            readme = seen.of(quests / name / "README.md")
            if readme is None:
                continue
            if readme["fields"].get("status") in ENDED:
                at = seen.ended(quests / name, readme)
                ended.append(name)
                if at >= now - LEFT_FOR:
                    lately.append((stamp(at), name, readme))
            else:
                seen.goes_on(quests / name)
                found.append(quest(quests / name, seen, readme))
        except (UnreadError, OSError, ValueError) as why:
            # One quest that can't be read costs the list that quest, and says so.
            print(f"open-quests: {name} is not listed: {why}", file=sys.stderr)
            unread.append(name)
    seen.tell()
    # A time to the minute orders as it reads, and two of one minute go by their ids.
    lately.sort(key=lambda one: one[:2], reverse=True)
    for moved, name, readme in lately:
        try:
            left.append(quest(quests / name, seen, readme, moved))
        except (UnreadError, OSError, ValueError) as why:
            # Named as unread and not as ended, as a quest that can't be read is.
            print(f"open-quests: {name} is not listed: {why}", file=sys.stderr)
            ended.remove(name)
            unread.append(name)
    return found, ended, sorted(unread), left


def its_own(value: object, shape: re.Pattern[str]) -> bool:
    """Say whether a field of a line said is text of the shape the harness writes it in."""
    return isinstance(value, str) and bool(shape.fullmatch(value)) and not secret(value)


def said_line(written: bytes, quests: dict[str, Json]) -> Json | str | None:
    """Give one line the person said, why it doesn't go out, or None for one nobody typed.

    A line that isn't the harness's record of one raises ValueError: any process of the
    account can write the file, so nothing of a line goes out but what is shaped as its own.
    One that goes out is given with its words as they were said, still to be weighed, and
    one said to no quest with none of its words, withheld as that.
    """
    short = len(written) <= MOST_OF_A_SAID_LINE
    read = json.loads(written.decode("utf-8", errors="replace")) if short else None
    line: Json = read if isinstance(read, dict) else {}
    how, quest, words = line.get("how"), line.get("quest"), line.get("words")
    if how == SAID_AT_A_START:
        return None
    shaped = {"at": SAID_AT, "session": SAID_TO, "address": ADDRESS, "machine": MACHINE}
    plain = {name: line.get(name) for name in shaped}
    if (
        not isinstance(how, str)
        or how not in SAID_BY_HAND
        or not isinstance(words, str)
        or "quest" not in line
        or not (quest is None or its_own(quest, QUEST))
        or not all(its_own(plain[name], shape) for name, shape in shaped.items())
    ):
        raise ValueError
    if quest is None:
        return {**plain, "quest": None, "how": how, "withheld": NO_QUEST}
    listed = quests.get(quest)
    if listed is None:
        return NOT_LISTED
    if listed.get("home"):
        return AT_HOME
    return {**plain, "quest": quest, "how": how, "words": words}


def as_said(line: Json) -> Json:
    """Give a line the person said as it goes out: its words weighed and cut, or withheld."""
    goes = {name: value for name, value in line.items() if name != "words"}
    # A line's ends are spaces on the way out, so two words a line apart stay two, and half
    # of a pair of marks, which no file can hold, goes out as the mark for what can't be read.
    whole = line["words"][: MOST_GONE_THROUGH + 1].translate({10: 32, 13: 32})
    text, withheld = weighed(whole.encode("utf-8", "replace").decode("utf-8"), MOST)
    if withheld:
        goes["withheld"] = withheld
    else:
        goes["text"] = text[:MOST]
        if len(text) > MOST:
            goes["cut"] = True
    return goes


def newest(day: bytes) -> tuple[list[bytes], int]:
    """Give a day's newest lines and how many before them are left out, splitting only those.

    A day is split as the bytes it is, so what it costs to hold is its size whatever it says.
    """
    lines = day.rstrip(b"\n").rsplit(b"\n", MOST_SAID)
    if len(lines) <= MOST_SAID:
        return [line for line in lines if line], 0
    return [line for line in lines[1:] if line], lines[0].count(b"\n") + 1


def of_the_days(folder: pathlib.Path, last: set[str]) -> Named:
    """Give a folder's files of those days, how many are dated ahead, and why it stopped.

    With them, how many go under no day's name, each counted as another's.
    """
    read: list[str] = []
    ahead = other = 0
    with os.scandir(folder) as entries:
        for gone, entry in enumerate(entries):
            if gone == MOST_NAMES:
                why = f"it holds more than {MOST_NAMES} names: the rest are not read"
                return read, ahead, other, why
            if not SAID_FILE.fullmatch(entry.name):
                other += 1
            elif entry.name[:10] in last:
                read.append(entry.name)
            else:
                ahead += entry.name[:10] > max(last)
    return read, ahead, other, ""


def days_files(folder: pathlib.Path, told: Json) -> list[str]:
    """Give the names of the files of the last days, by the clock, that a pass reads.

    A file dated past tomorrow is one the clock hasn't come to, and with one more than a
    pass reads is counted as unread. A folder that isn't there is no record yet; one that
    is no folder of its own, which is never opened, or that can't be gone through, or not
    to its end, is said as that and counted as one file unread.
    """
    today = dt.datetime.now().astimezone().date()
    last = {(today + dt.timedelta(days=1 - back)).isoformat() for back in range(DAYS_SAID + 1)}
    found: Named = ([], 0, 0, NO_FOLDER)
    try:
        if stat.S_ISDIR(folder.lstat().st_mode):
            found = of_the_days(folder, last)
    except FileNotFoundError:
        return []
    except OSError as why:
        # Whatever a listing that failed part way had found goes uncounted with it.
        found = ([], 0, 0, why.strerror or str(why))
    told["there"] = True
    names, ahead, other, refused = found
    told["other"] += other
    if refused:
        told_as = f"open-quests: what was said in {folder} is not all listed: {refused}"
        print(told_as, file=sys.stderr)
        told["unread"] += 1
    read = sorted(names)
    over = len(read[:-MOST_DAYS_FILES])
    if ahead or over:
        told["unread"] += ahead + over
        print(
            f"open-quests: {ahead} files of what was said are dated ahead of the clock "
            f"and {over} are more than a pass reads: not listed",
            file=sys.stderr,
        )
    return read[-MOST_DAYS_FILES:]


def going(written: bytes, quests: dict[str, Json], told: Json) -> Json | None:
    """Give a line said that goes out, or None for one that doesn't, counted as what it is."""
    try:
        line = said_line(written, quests)
    except ValueError, RecursionError:
        told["torn"] += 1
        return None
    if line is None:
        told["started"] += 1
    elif isinstance(line, str):
        told["kept"][line] = told["kept"].get(line, 0) + 1
    else:
        return line
    return None


def said(folder: pathlib.Path | None, found: list[Json], clock: Clock) -> Json | None:
    """Give what the person said to sessions here these last days, or None where none is asked.

    With the lines go the days read, how many lines nobody typed, how many were no line of
    the record, how many go unsaid and why, how many the newest of a day or of a pass left
    out, how many files couldn't be read, and how many in the folder are no day's. The
    newest are taken first, and past a pass's most, or the time it weighs them in, a line
    is counted and not weighed. One said to no quest has no words to weigh and, once among
    a day's newest, takes none of a pass's places for those that have: the newest of those
    go after the rest, so many a pass, and one before them is counted under why.
    """
    if folder is None:
        return None
    counted = {"started": 0, "torn": 0, "left_out": 0, "unread": 0, "other": 0}
    told: Json = {"there": False, "days": [], **counted, "kept": {}}
    lines: list[Json] = []
    to_none: list[Json] = []
    days: set[str] = set()
    quests = {line["id"]: line for line in found}
    for name in reversed(days_files(folder, told)):
        try:
            written, before = newest(raw(folder / name, MOST_OF_A_DAY))
        except UnreadError as why:
            print(f"open-quests: a day of what was said is not listed: {why}", file=sys.stderr)
            told["unread"] += 1
            continue
        days.add(name[:10])
        told["left_out"] += before
        for one in reversed(written):
            line = going(one, quests, told)
            if line is None:
                continue
            if "words" not in line:
                to_none.append(line)
            elif len(lines) < MOST_SAID_A_PASS and clock.weighs():
                lines.append(as_said(line))
            else:
                told["left_out"] += 1
    if clock.left_lines:
        print(f"open-quests: {LINES_LEFT}", file=sys.stderr)
    if len(to_none) > MOST_SAID_TO_NONE:
        told["kept"][NO_QUEST] = len(to_none) - MOST_SAID_TO_NONE
    goes = lines[::-1] + to_none[:MOST_SAID_TO_NONE][::-1]
    return {**told, "days": sorted(days), "lines": goes}


def laid(path: pathlib.Path, holds: bytes) -> Json:
    """Lay one file of the list, and give what the index says of it."""
    lay(path, holds)
    return {"name": path.name, "bytes": len(holds), "sha256": hashlib.sha256(holds).hexdigest()}


def write(
    quests: pathlib.Path, into: pathlib.Path, seen: Seen, lines: pathlib.Path | None = None
) -> Json:
    """Read every quest and lay what each leaves open, one pass at a time."""
    read_ = every(quests, seen)
    # Kept before the list is laid, so a pass that can't lay one, or is stopped as it weighs
    # what was said or lays it, reads on too.
    seen.keep()
    return written(quests, into, read_, seen, said(lines, read_[0], seen.clock))


def written(
    quests: pathlib.Path,
    into: pathlib.Path,
    read_: Read,
    seen: Seen,
    told: Json | None,
) -> Json:
    """Lay what a pass read, where it read some quest or the standing list names none."""
    if not any(read_):
        # Quests that all went at once are a folder gone astray, not work all done. A list
        # that names none already is laid again, so an account with no quest yet fails nothing.
        # One that names its quests only as unread, as a late pass may lay, names them.
        last = standing(into)
        counted = (last.get(held) for held in ("quests", "ended"))
        if any(isinstance(count, int) and count > 0 for count in counted) or last.get("unread"):
            none = f"{quests}: {NO_QUESTS}"
            raise UnwrittenError(none)
    into.mkdir(parents=True, exist_ok=True)
    held = os.open(into, os.O_RDONLY | os.O_DIRECTORY)
    try:
        try:
            fcntl.flock(held, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError as why:
            busy = f"{into}: {BUSY}"
            raise UnwrittenError(busy) from why
        except OSError:
            # A folder that takes no lock, as on some shares, is written without one: the
            # timer starts one pass at a time, and the lock is for a pass run by hand beside it.
            pass
        return listed(into, read_, seen, told)
    finally:
        os.close(held)


def said_parts(into: pathlib.Path, goes_by: str, told: Json) -> Json:
    """Lay what the person said in parts as the quests are laid, and give the index's word."""
    lines = told["lines"]
    named = [
        {
            **laid(
                into / f"open-quests-lines-{goes_by}-{at:02d}.json",
                b"[\n" + b",\n".join(part) + b"\n]\n",
            ),
            "lines": len(part),
        }
        for at, part in enumerate(parts([encoded(line) for line in lines]))
        if part
    ]
    return {
        **{name: count for name, count in told.items() if name != "lines"},
        "said": len(lines),
        "withheld": sum(1 for line in lines if "withheld" in line),
        "parts": named,
    }


def held_back(lines: list[Json]) -> Json:
    """Count what is held back of quests' lines: those kept home, and the words withheld."""
    return {
        "kept_home": sum(1 for line in lines if line.get("home")),
        "withheld": sum(
            1
            for line in lines
            for document in line.get("documents", [])
            for item in document["items"]
            if "withheld" in item
        )
        + sum(1 for line in lines if "title_withheld" in line),
    }


def left_parts(into: pathlib.Path, goes_by: str, left: list[Json]) -> Json:
    """Lay what the quests that ended lately left, in parts, and give the index's word.

    No more parts are laid than a pass lays of them: the quests past those, the first to
    have ended, are counted.
    """
    split = [part for part in parts([fitted(line) for line in left])[:MOST_LEFT_PARTS] if part]
    goes = left[: sum(len(part) for part in split)]
    named = [
        {
            **laid(
                into / f"open-quests-left-{goes_by}-{at:02d}.json",
                b"[\n" + b",\n".join(part) + b"\n]\n",
            ),
            "quests": len(part),
        }
        for at, part in enumerate(split)
    ]
    return {
        "days": LEFT_FOR // (24 * 60 * 60),
        "quests": len(goes),
        "more": len(left) - len(goes),
        "with_open_lines": sum(1 for line in goes if line["open"]),
        "open_lines": sum(line["open"] for line in goes),
        "unread_documents": sum(line.get("unread_documents", 0) for line in goes),
        **held_back(goes),
        "parts": named,
    }


def listed(
    into: pathlib.Path,
    read_: Read,
    seen: Seen,
    told: Json | None = None,
) -> Json:
    """Lay the parts of what was read under the letter free for them, then the index."""
    found, ended, unread, left = read_
    goes_by = letter(into)
    named: list[Json] = []
    for at, part in enumerate(parts([fitted(line) for line in found])):
        holds = b"[\n" + b",\n".join(part) + b"\n]\n"
        name = f"open-quests-{goes_by}-{at:02d}.json"
        named.append({**laid(into / name, holds), "quests": len(part)})
    gone = json.dumps(ended, separators=(",", ":")).encode() + b"\n"
    index: Json = {
        "version": VERSION,
        "at": stamp(dt.datetime.now(dt.UTC).timestamp()),
        "quests": len(found),
        "ended": len(ended),
        "ended_list": laid(into / f"open-quests-ended-{goes_by}.json", gone),
        "unread": unread,
        "unread_documents": sum(line.get("unread_documents", 0) for line in found),
        "with_open_lines": sum(1 for line in found if line["open"]),
        "open_lines": sum(line["open"] for line in found),
        **held_back(found),
        "files_read": seen.read_now,
        "parts": named,
        "left": left_parts(into, goes_by, left),
    }
    if told is not None:
        index["lines"] = said_parts(into, goes_by, told)
    lay(into / INDEX, json.dumps(index, indent=1).encode() + b"\n")
    # What goes: a part of this letter a longer pass laid, one under a name parts first went by,
    # and what a pass that was stopped left half written. The other letter's stand until the
    # next pass lays over them, so one copying the folder as the index turned finds them whole.
    kept = {part["name"] for part in named} | {index["ended_list"]["name"]}
    kept |= {part["name"] for part in index.get("lines", {}).get("parts", [])}
    kept |= {part["name"] for part in index["left"]["parts"]}
    other = "b" if goes_by == "a" else "a"
    last = re.compile(rf"open-quests-(?:ended-{other}|(?:lines-|left-)?{other}-\d\d+)\.json")
    for entry in os.scandir(into):
        if OURS.fullmatch(entry.name) and entry.name not in kept and not last.fullmatch(entry.name):
            with contextlib.suppress(OSError):
                pathlib.Path(entry.path).unlink()
    return index


def main() -> int:
    """Run the one thing it does, and say what it wrote."""
    asked = argparse.ArgumentParser(
        prog="open-quests", description=(__doc__ or "").split("\n", maxsplit=1)[0]
    )
    does = asked.add_subparsers(dest="does", required=True)
    writes = does.add_parser("write", help="read the hyphae and write what each leaves open")
    writes.add_argument(
        "--quests", type=pathlib.Path, required=True, help="the folder the hyphae are kept in"
    )
    writes.add_argument(
        "--into", type=pathlib.Path, required=True, help="the folder the index and its parts go in"
    )
    writes.add_argument(
        "--seen",
        type=pathlib.Path,
        help="a file to keep what was read in, so only what moved is read again",
    )
    writes.add_argument(
        "--lines",
        type=pathlib.Path,
        help="the folder the harness keeps what the person said in, to list its last days",
    )
    writes.add_argument(
        "--reads-for",
        type=float,
        default=READS_FOR,
        help="how many seconds into a pass a file is still read afresh",
    )
    writes.add_argument(
        "--weighs-for",
        type=float,
        default=WEIGHS_FOR,
        help="how many seconds into a pass a line the person said is still weighed",
    )
    told = asked.parse_args()
    if not told.quests.is_dir():
        print(
            f"open-quests: {told.quests} is no folder, so there are no hyphae to read",
            file=sys.stderr,
        )
        return 1
    try:
        clock = Clock(told.reads_for, told.weighs_for)
        seen = Seen(told.seen, clock)
        index = write(told.quests, told.into, seen, told.lines)
    except UnwrittenError as why:
        print(f"open-quests: no list is written: {why}", file=sys.stderr)
        return 1
    except OSError as why:
        where = "" if told.into.is_dir() else f" ({told.into} is not there and can't be made)"
        print(f"open-quests: the list can't be written: {why}{where}", file=sys.stderr)
        return 1
    print(
        f"{index['quests']} open hyphae, {index['with_open_lines']} of them with "
        f"{index['open_lines']} open lines, in {len(index['parts'])} parts; "
        f"{index['kept_home']} kept home, {index['withheld']} lines withheld, "
        f"{len(index['unread'])} hyphae and {index['unread_documents']} documents unread, "
        f"{index['files_read']} files read"
    )
    left = index["left"]
    print(
        f"{left['quests']} hyphae ended in the last {left['days']} days, "
        f"{left['with_open_lines']} of them leaving {left['open_lines']} lines unticked; "
        f"{left['kept_home']} kept home, {left['withheld']} lines withheld, "
        f"{left['unread_documents']} documents unread"
        + (f"; {left['more']} more ended in them than a pass lists" if left["more"] else "")
    )
    if "lines" in index:
        lines = index["lines"]
        print(
            f"{lines['said']} lines said over {len(lines['days'])} days, {lines['withheld']} "
            f"of them withheld; {sum(lines['kept'].values())} more unsaid, {lines['started']} "
            f"nobody typed, {lines['torn']} no line of the record, {lines['left_out']} left out; "
            f"{lines['unread']} files unread and {lines['other']} no day's"
            if lines["there"]
            else "no record of what was said is there yet"
        )
    if seen.unkept:
        # A pass that couldn't keep what it read has laid its list and fails all the same: a
        # failed unit is seen, and one line among an hour's is not. Its last word is where
        # and why, in the system's few words: a unit's state shows its last lines, cut to fit.
        sent()
        print(f"open-quests: {FAILED_UNKEPT}: {seen.unkept}", file=sys.stderr)
    return int(bool(seen.unkept))


if __name__ == "__main__":
    sys.exit(main())
