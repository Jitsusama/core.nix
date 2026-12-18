"""Type into the portal in the account's kitty on niri, and hold it to what the keys did.

    portal-in-kitty-on-niri.py NODE PICTURES MARK COMMAND...

Starts NODE, the stand-in node, on the socket of a realm under the runtime
folder, as his own node's is, with COMMAND, the words that join a cell, and
a kitty running `portal --hold` in that realm on the niri in
NIRI_SOCKET, five times over. The first is run with `--wait` as well, as the
launcher's row runs it, after the stand-in node is told its machine has
just booted, so it holds no session's cell. First it types with wtype,
Shift+Escape with Shift held as a
keyboard sends it and the rest as text, and fails unless each of these holds
by its deadline:

- before any key, kitty's screen says no session is here yet and that the
  portal waits for one, where the portal was typed and with no window of a
  cell's drawn; then the stand-in node is told its sessions are begun again,
  and with no key pressed the portal opens as the next step says, which
  takes the portal waiting on the node's watch of its cells in place of
  ending with nothing found to open;
- the window is titled MARK, the theme's mark for the portal, and then the
  title of the one cell that needs Joel, kitty's screen holds what that
  cell printed, and the portal's line says Normal, the keys the window's
  over a cell it has just opened;
- after wlrctl turns the pointer's wheel back over the cell the portal's
  line says Normal and the cell's newest line is scrolled away, and after
  it turns as far on that line is shown again, which takes the portal
  asking kitty for the mouse and kitty telling it of the wheel;
- after wlrctl clicks on one of the lines the cell numbered, V and y put
  that numbered line on the clipboard, and after a click a few rows lower
  they put there a line the cell numbered higher, which takes kitty telling
  the portal of a button and the portal putting Normal's cursor under it;
- after Escape the portal's line says Normal, which takes kitty
  sending the key as the portal reads it;
- after a search, V and y the desktop's clipboard holds the line searched
  for, which takes the portal reading Vim's keys and kitty passing on what
  was copied; and after w, v and $ the portal's line says letters are
  selected, and after y the clipboard holds that line from its second word
  with the end of line, which takes Visual's cursor standing a square past
  the line's last letter, as Vim's does; and after "+yy it holds the whole
  line again, which takes the portal reading a register's mark and name as
  Vim does, where the + alone would take the cursor a line down;
- after Space and f the finder's preview says what the cell that needs Joel
  does now, and the row of a cell that took a turn five and a half hours
  before says so, and then, no key pressed, the preview says what the node
  says the cell does next, which takes the portal watching that cell's
  session;
- after Escape, V, j and j the portal's line says three lines are selected,
  and after y the clipboard holds the list's first three rows as they read,
  each cell's name and its address, the one that needs Joel and then the
  two whose turns were the newest, and the line says three lines were
  yanked, which takes the list's rows being copied as lines of a buffer;
  after g and v the line says three lines are selected again, and Escape
  ends that selection;
- after - the finder names each thing it lists, and after j and
  Return it lists the cell that needs Joel with what that cell asks him;
  after -, j and Return it lists the two cells the check says a window of
  the realm's showed before the turn each last took, and no other; after j
  and Return on the one whose session ended the portal's line says it has
  nothing to join, and the list gone in to again holds the other alone;
  after Return on a quest, / and a word it lists the cell of that quest
  that was told the word with that row under it, and no cell of another
  quest that goes by it;
  after -, j, j and Return from what he said it lists what every cell says
  of itself, did, was told by him and murmured under each cell, and after /
  and a word the two cells that say it, were told it or murmured it with the
  rows of each that hold it, which takes the portal asking the node for
  every session's lines and for what its cells murmured; after / and a word past where a row is
  cut, Escape and j, the preview beside the list says that row whole;
  after / and a word only the log of one cell's session holds, written
  here as pi writes its own, that cell is listed with what he typed to it
  and what its model wrote back, a row each, and nothing a tool printed
  or the model thought, which takes the portal reading that log; after /
  and a word only a cell with no log here wrote, that cell is listed with
  the newest line its model wrote, the one he typed and a row that counts
  the older lines that hold the word, which takes the portal asking the
  node a recall of it and the stand-in node answering as a reader on that
  cell's machine would, and the row he typed on says at its end how many
  cells on other machines the word wasn't looked for in, those the
  stand-in node says it left unread;
  out in the list of every cell, after the name of one, Escape and d
  twice the line asks whether to close it, Escape keeps it, and d twice
  and Return close it: the line says it is closing, and once the stand-in
  node says it has ended its row goes and the line says it closed, no key
  pressed; then u has the line say the cell is being brought back and its
  row returns once it runs, which takes the portal handing its session, its
  folder, the fence it ran under and the word that it opens no window of
  its own to the `qs` on the path, a stand-in for the
  desktop's shell that tells the stand-in node the session runs again under
  that fence, and its row returns and the
  line says it is back, no key pressed; d twice and Return close it once
  more, and after the name of another close that one, each its own close,
  and 2 and u have the line say both are being brought back, and that both
  are back once the stand-in node says they run; a dot then has the line
  ask whether to close the cell the last close took, as that close asked,
  and Escape keeps it; and `:q` and
  Return put the finder away;
- after F1 the finder lists the portal's keys, the first place they work
  in over the key pressed there; after / and words of what a key does the
  two keys that close the window are listed and that place is not; after
  Escape, j and Return the line says the key chosen opens nothing and
  where it is pressed; `:q` and Return put the list away, and Space and ?
  and then `:help` and Return each float it again, which takes kitty
  sending F1 as the portal reads it;
- after g and O the finder lists the parts of the cell's screen, its two
  boxes one row said as a closed fold is; after / and a word of the second
  box one part answers, and after Return, V and y the clipboard holds that
  box's line, which takes the portal going to the line that holds the word;
- after G, z and M the cell's screen shows those boxes as that one row
  where they are; a search for the word in the second box opens them, z and
  a closes them again and z and R opens them;
- after Space and f again, the name of a cell that doesn't need him and
  Return, the window is titled by that cell and the portal's line says
  Normal still, and the cell's name said over its screen with its letters
  set apart is gone with no key pressed; it stands a second and a half,
  which a busy builder can miss, so it is pictured where a look comes in
  time and held to nothing else here, the crate's own tests holding it to
  its moment; once the stand-in node is told the cell that needs him wants
  its page seen again, Space and n have the window titled by that cell and
  the row under the line say that look and that g and x open its page, by
  its address whole, nothing handed to the desktop's opener until g and x
  hand it that page once, the row then saying its session is being told he
  saw it, and Ctrl and 6 go back, which takes the portal saying a look that
  opens elsewhere as the key to the next cell that needs him comes to it,
  opening nothing by a key that only goes on, and telling its session he
  saw it once its page has opened; and after i the keys are the chosen
  cell's;
- after niri is told to go to the workspace below and back, the name is
  pictured again where a look comes in time, the window having heard the
  desktop's focus come back to it, and is gone with no key pressed, the
  keys still the cell's;
- after Page Up, pressed and let go while the keys are that cell's, the
  cell's screen holds the key as kitty spells it for a cell that asked for
  its keyboard protocol, pressed and then let go, each ended once, which
  the cell's terminal echoes there since the stand-in reads no keys; and
  after Shift+Escape there it holds Escape alone, spelled the same way,
  which takes kitty telling the two apart and the portal sending the cell
  its own;
- after Escape there, I, then A, then g and i each give that cell the keys
  as i did, Escape taking them back between, which takes every key his
  editor begins typing with on a line beginning it here;
- after Insert there the keys are that cell's as after i, and Escape takes
  them back; after g twice, Page Down turns a page on, two rows short of
  the view as Ctrl+F's is, and Page Up turns it back to the oldest line;
  after End, and then y and Home, the clipboard holds the oldest line but
  its last letter, and after y and End that line whole, which takes kitty
  telling the keys beside the arrows and the portal reading each as the
  letter his editor reads it as; after w, g and a the row under the line
  says the letter under the cursor and its number in his editor's words;
  and after w, y and e the clipboard holds that line's second word, and
  after p and G the cell's screen holds that word between the marks a
  paste in brackets opens and ends with, which takes the portal reading
  the desktop's clipboard and handing the cell what it held as a paste;
- after Escape, [ and b the window is titled by the cell over that
  one in the finder's list, the one whose turn was the next newer, which
  takes the cells he goes round being in the list's order: by their names
  the one before it is another;
- Escape, `:q` and Return close the window, and the portal and kitty
  end well;
- the socket that stands in for the login's journal, which the portal is
  told of by PORTAL_JOURNAL, then holds what the portal said of that window
  under its own name: first that it opened, a note its line showed him, and
  last that he closed it.

Then the stand-in node is told Joel answered the cell that needed him, and a
second kitty runs the portal as the first did, with no cell named. It fails
unless the window is titled by the cell he chose in the first, the portal's
line saying Normal and no finder over it, which takes the portal keeping
where he was;
unless `:` and Up, before any line is run in it, give the line the first
window ran last, which takes the portal keeping the lines he ran in a file
the realm's next window opens with;
unless, once the cell of the buffer shown before is closed from the list of
every cell, `:ls` lists that buffer still, by what its cell was called and
that its session ended, and `:b` with its number says it has no cell by that
name, which takes the portal keeping what a buffer's cell last said of
itself and asking the node what became of its session;
unless, once a cell opened there is closed and the node says it brings that
cell's session back, `:ls` says of its buffer that it waits to start and
`:b` with its number says it isn't up yet and why, in the node's words,
which takes the portal reading what the node says of a session's return;
unless `:Sprout ++in=`, the letters of a zone's last step and Tab write
that zone after `++in=` on the line itself, which is left with nothing run;
unless `:Sprout`, the first letters of a folder of his home and Tab write
that folder bare, as the line reads one said first, with no `++in=`;
unless `:Sprout!`, some work and Return have the row under the line ask
where it begins before the node is asked;
unless letters no place holds have the line say no place matches them,
and the line emptied have it ask again; unless the letters of a zone's
last step list that zone over the one that only begins with them, though
the command lists it after, Tab writes it, and Return has the line say the
machine that work started on, and then, no key pressed, the window titled
by the cell of that work, which takes the portal asking the node's command,
here the stand-in for it (mycelium-standing-in.py), where work can begin,
putting first the place named whole, asking the node for the work on its
own socket as the window, no agents daemon being here, with the zone he
chose by its name, finding the cell by the hold the node answered, and
opening it;
unless, on that cell, `:Sprout` and work that names no place and has no
machine to run on have the line say it isn't sprouted and the node's why;
unless `:Sprout` and other such work have the row under the line say it is
sprouting with no repository, counted in seconds, asked by the node's
command as the socket's line takes no place by a word for work that needs
no cloud machine, until the stand-in node is told the work starts, then,
once a command line opened and left puts
the line's note away, that its cell isn't here yet, counted on; unless,
three minutes from that start and no key pressed, the line says no cell
came and that it's listed once it's here; and unless, the stand-in node
told the cell has come, the line says it by its address and what opens
it, the window titled as it was,
which takes the portal asking again with no repository work the node's
command says needs one, counting on what it waits for where he reads it,
and never opening under him a cell that came after its bound;
unless, back on the cell shown before it, `:Looks` and Return list the
screen that work's session points him at in its presence, which nothing
here opens, Return on its row has the window titled by that work's cell
again with the list gone, nothing more handed to the desktop's opener, and
`:Looks` then says no look has come, which takes the portal leading a look
at something on its session's own machine to that session's cell and
telling the session he saw it as that cell is shown;
unless `:Looks` and Return list the page the cell that needs him points at,
Return on its row hands that page's address, once, to the desktop's opener,
here a stand-in that keeps what it is handed and opens nothing, the row
under the line then says that cell is being told he saw it, and the list, no key
pressed, keeps the one other look alone, a file in his home that a session
needing nothing of him says in its presence with no want raised, which
takes the portal asking the node for each session's want, running the
opener, answering the want as Joel once it ends well, and asking the node
for the list again; unless Return on that row hands the file's whole path
to the opener after the page, the row under the line says that session is
told he saw it, and the list, no key pressed, keeps the last look alone, a
file of a session on another machine, which takes the portal reading a
look off a presence, opening a file of a session here, and answering by
the look's own id; unless Return on that last row hands the opener a copy
of that file, made in the login's runtime folder and named by the sum of
its bytes, that says what the quest's folder here holds of it, the row
under the line says that session is being told he saw it, and the list, no key
pressed, keeps one look alone, a page whose session asks him to pick one
of two answers, which takes the portal running the program that copies a
look's whole file out of its quest's folder, here the one his launcher
runs, and handing the opener the copy and never the path the look names;
unless Return on that row lists the look's answers under a row that opens
it, its side saying every step of an address wider than the side is, on
more rows than one, which takes the portal breaking a word too long for a
row where it would have cut it, `-` puts the list of looks back with that
look still in it, Return again has its side, which says more than its
rows hold, count the lines under them and say nothing yet of what Return does, Shift+Down pages it
on to where it says that with the lines above counted, Shift+Up pages it
back to its top, `jj` and Shift+Down have it say Return picks the second
answer, and Return has the row under the line say its session is being told he
picked that answer by its label, nothing more handed to the opener, and
the list, no key pressed, says no look has come, which takes the portal
going a level in from a look that offers answers, sending nothing as he
leaves it, kitty telling Shift held with an arrow from the arrow alone,
the portal paging a side by the keys his editor's finder pages its
preview by and beginning the side of each row he comes to at its top, and
answering by the look's id with the answer's own words;
and unless Escape, `:q` and Return close that window as well.

Then a third portal is run in a kitty of its own, with no name, and the walk
fails unless it opens in Normal, no finder over it, on the cell of the work
the second started, which takes the portal keeping a cell `:Sprout` opened
as the one he was in last though he never gave it the keys; and unless `:b`
with the number of the buffer whose session the node brings back, typed
before the buffers are listed, says it isn't up yet and why, which takes the
portal asking the node what became of the buffers it kept as it opens, and
not only once he lists them; unless `:restart` and Return leave the same
kitty showing the same cell in Normal, the journal told that he started the
portal again and then of an opening on the cell the window before it opened
on, which takes the program his login finds taking the place of the one
running, in its terminal, as that command starts his editor again; and
unless `:q` and Return close the window that program holds.

Then a fourth is run in a kitty of its own with the address of a cell, the
one whose session's log is written here as pi writes its own, and the walk
fails unless the window is titled by that cell; unless, after Escape,
`:Record` and Return, kitty's screen holds what he typed to that session and
the two lines its model wrote back, and nothing the cell printed, a tool
printed or the model thought; unless it holds a row of each other kind a
record has, the day he typed it over his words, a call by its tool and what
it ran, a call that failed by what it printed, a peer's message by when, who
and as what, a job by its number and how it ended, one that failed among
them, and the note where a summary took the talk's place, with none of the
harness's own sentences over them, so the picture of that screen is every
kind of row as his kitty draws it; the row under the line saying whose record is
read, by that session's name whole, and that `:q` goes back, and nothing
else, since nothing else on the screen names the session, which takes the
portal running the program beside it on a terminal of its own in the cell's
place and that program reading the log; unless g twice, j twice, V and y put what
he typed on the clipboard, and a search for a word only the second line its
model wrote holds, V and y put that line there, which takes Normal's keys
going about the record as they go about a cell; unless, from the record's
top, ] twice, j twice, V and y put there what he typed next, four minutes
on, past all that came of the first, g and O list those two things he typed
and nothing else, each after the day and time over it, and Return on the
first puts the list away and goes to the row over it, which takes a record's
parts being the things he typed; unless `:q` and Return show the cell again
in the window still open, its name not said over it, since he went to no
other cell, its prompt as it was, no key pressed over the record having
reached it; and unless Escape, `:q` and Return close that
window too.

Then a fifth is run in a kitty of its own with the address of the cell the
stand-in node says runs on another machine, once wl-copy has put a picture
on the desktop's clipboard, one longer than a single piece of a crossing.
It fails unless, with the keys the cell's, Ctrl+V has the path of a file
typed at that cell's prompt as a paste, under the folder a picture is
written in for that cell's session, the journal told a picture was being
sent; unless that file holds the picture byte for byte, is his account's
alone to read, and nothing is left beside it, which takes the window
reading that cell's record as one on another machine than the node's own,
reading the clipboard itself, and running the node's command, here a
stand-in that runs on this machine what it is asked to run on that one,
once for the folder, once for each piece and once to join them; and unless
Escape, `:q` and Return close that window too.

What is on the screen is read as kitty tells it over its own socket, which
is text and what a step waits on before the next key goes. After each step
the screen is written to PICTURES as a PNG once it holds still, for a person
to look at: no step is held to what a picture shows. A step that fails says what niri,
the clipboard and kitty's screen held, since a failed build keeps no
picture. Long because it is one walk of one desktop from the window's
opening to its close, each step standing on the screen the last one left.
"""

import hashlib
import json
import os
import re
import socket as sockets
import subprocess
import sys
import threading
import time
from dataclasses import dataclass
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Callable

# How long, in seconds, each step has, and each program asked something has
# to answer: kitty draws in software here, on a builder that may be running
# many builds beside this one.
DEADLINE = 120
# How long, in seconds, between looks at what a step waits for.
LOOK = 0.2
# How long, in seconds, the screen has to stay the same to count as still.
STILL = 0.5
# How long, in seconds, the portal says a cell's name over its screen.
MOMENT = 1.5
# How long, in seconds, a program told to end has before it's killed.
PATIENCE = 10
# The scale Joel's laptop runs its screen at, so the pictures are as he sees it.
SCALE = "1.5"
# The title the stand-in node gives its one cell that needs Joel.
NAMED = "\u03c0 - The Mirror Builds Every Hour - core.nix"
# That cell's name as the portal says it over the cell a window opens on,
# which is gone a second and a half on and so is waited out, not waited for.
OPENED = "T h e   M i r r o r   B u i l d s   E v e r y   H o u r"
# What a portal asked to wait says while the node holds no session's cell,
# and what the stand-in node is told of a boot, by two asks no node has:
# that its machine has just booted, and that its sessions are begun again.
NONE_YET = "no session is here yet: waiting for one"
BOOTED = "standing-in-booted"
BEGUN = "standing-in-begun"
# A line the stand-in cell prints, with the end of line a yank of whole
# lines takes with it as Vim's does, and words only that line holds.
YANKED = "waits on  rooms link to rooms\n"
SOUGHT = "waits on"
# That line from its second word, with the end of line a yank by letters
# takes where it ends on the square past the line's last letter.
TO_ITS_END = "on  rooms link to rooms\n"
# What the portal's line opens with to name a mode, three
# capitals each: Normal, whatever is typed on the row under the line, a
# selection of whole lines and one of letters. Which thing is typed that row
# says by what it opens with, a command by its colon.
NORMAL = "NOR"
COMMANDING = ":"
TYPING = "CMD"
LINES = "V-L"
LETTERS = "VIS"
# What the stand-in node says the cell that needs Joel does now: the first
# when the finder comes to rest on it, and the second a few seconds on.
DOES = ("Reading what the build said", "Cutting the next build")
# What is typed in the finder to choose a cell that doesn't need Joel, and
# the title the stand-in node gives that cell.
CHOSEN = "steward"
LEFT = "\u03c0 - The Steward Keeps What Waits on Joel - core.nix"
# What starts new work from the command line, the work in the words the
# stand-in node names its cell by; what the line says once the stand-in
# node answers on its socket, that node's machine; and the title
# that node gives the cell of that work.
SPROUTS = ":Sprout! Tidy the Old Room"
SPROUTED_ON = "sprouted on kestrel"
# What the line says as it asks where that work begins, and what the row
# under it opens with while a place is typed; letters no place the
# stand-in lists holds, and what the line says of them; the last step of
# the one zone the stand-in starts work in, that zone, and the zone it
# lists before it, which only begins with that step.
ASKS_WHERE = "it needs a place"
PLACING = "in: "
NO_SUCH_PLACE = "zz"
NO_PLACE = "no place matches zz"
NAMES_A_PLACE = "reef"
PLACE = "//strait/reef"
# What opens a `:Sprout` line that names its place itself.
SPROUTS_IN = ":Sprout ++in="
# A `:Sprout` line, typed on one already begun, that opens on a folder of
# his home with nothing before it, and the one such folder the stand-in
# lists, as Tab writes it.
SPROUTS_AT_HOME = "Sprout ~/s"
AT_HOME = ":Sprout ~/src/core.nix"
BEGINS_WITH_IT = "//strait/reef-build"
SPROUTED = "\u03c0 - Tidy the Old Room - core.nix"
# Work that names no place and has no machine to run on, as the stand-in for
# the node's command reads its words, what the line says of it and the
# node's why; other such work, which starts once the stand-in node is told
# so, and what the row under the line says while it's on its way.
NO_MACHINE = ":Sprout Build Where Nothing Builds"
NOT_SPROUTED = "not sprouted"
WHY_NOT = "nowhere: kestrel isn't a cloud machine; and no provider offers a machine"
UNHOUSED = ":Sprout Count What the Gate Turned Away"
ON_ITS_WAY = "sprouting with no repository"
# What the walk tells the stand-in node of that work: that it starts, that
# its cell has come and that the cell has gone. What the row under the line
# says of it started with no cell here, the seconds that row is held to
# counting past, what the line says at the bound, and what it says of the
# cell that comes after, by the address the stand-in node gives it.
STARTS = "standing-in-starts"
COMES = "standing-in-comes"
GOES = "standing-in-goes"
NOT_HERE = "its cell isn't here yet"
COUNTS_PAST = 100
NONE_CAME = "no cell after 180 s"
LISTED_ONCE = "it's listed once it's here"
CAME_LATE = "sprouted LATEST"
OPENS_LATE = ":e LATEST opens it"
# What `:Looks` lists of that work's session once it is among the cells,
# which is the title of the look its presence says: its own screen.
ITS_SCREEN = "The old room, as it is tidied"
# That cell's name as the portal says it over a cell it has just come to
# show, which stands there a moment.
LARGE = "T h e   S t e w a r d   K e e p s   W h a t   W a i t s   o n   J o e l"
# What the portal's line says while three rows of the finder's list are
# selected and once they're copied, and those rows as they read: the cell
# that needs Joel and the two whose turns the stand-in node says were the
# newest, each with its address. Then how the row of the cell it says took
# a turn five and a half hours before it started begins, and what that row
# says of the turn.
THREE = "3 lines"
TOOK = "3 lines yanked"
ROWS = [
    "The Mirror Builds Every Hour  MIRROR",
    "Gate on a Room, Run in the Sandbox It Builds  GATE01",
    "Rooms Link to Rooms  ROOMS1",
]
AGED = ("A Drawer Draws", " 5 h")
# What the cell's screen holds once Page Up is pressed and let go while the
# keys are the cell's: the key as kitty spells it for a cell that asked for
# its keyboard protocol, the escape said as the terminal echoes one.
PAGE_UP = ("-k", "Prior")
PAGED = "^[[5~^[[5;1:3~"
# Escape as kitty spells it for that cell, pressed and then let go.
ESCAPED = "^[[27u^[[27;1:3u"
# His keys for the buffer before the one shown, which over the cell chosen,
# the second he opened, is the cell the window started on and no row beside
# the chosen one in the list of every cell. Then what heads the list of
# buffers, what it says before the one shown and before the one shown
# before it, as his editor's `:ls` does, the keys that take the second off
# the list from its row, and what the line says once they have. Then what
# the list says, in the next window, before the buffer the first kept,
# which it showed last and so is the one to go back to, and before the
# cell that window opens on, listed after it.
BEFORE = "[b"
# His editor's own keys for the last buffer and the first.
TO_THE_LAST = "]B"
TO_THE_FIRST = "[B"
BUFFERS = "Buffers"
SHOWN = "1 %a"
ALTERNATE = "2 #h"
UNLISTS = "jdd"
UNLISTED = "buffer 2 deleted"
KEPT = "1 #h"
COME_TO = "2 %a"
# The line the first window ran last, which closed it, as the command line
# of the next says it once Up has gone back to it.
RAN_LAST = ":q"
# What the list of buffers calls the buffer whose cell was closed, the word
# its row then says became of its session, the command that asks for that
# buffer by its number, what the portal says of it then, and how that opens
# what the node still says its session was for, less the name said already.
LEFT_BEHIND = "The Steward Keeps"
ENDED_SO = "ended"
ASKS_FOR_IT = ":b 2"
NO_CELL = "no cell: The Steward Keeps"
WAS_FOR = "about: what he is asked"
# What is typed in the finder to open the one cell whose session the
# stand-in node says it brings back once its cell is closed, the title that
# node gives it, what the list of buffers calls it and says of its return,
# the command that asks for its buffer, and what the portal says then, with
# words of the node's why.
COMES_BACK = "launcher"
ITS_TITLE = "\u03c0 - The Launcher Finds a Cell by Its Name - core.nix"
COMING = "The Launcher Finds"
WAITS = "waits to start"
ASKS_FOR_THAT = ":b 3"
NOT_UP = "isn't up yet"
WHY = "short of memory"
# The command that starts the portal again in its own window, what the
# journal is told of the window that command ended, and how an entry that
# says a window opened begins.
RESTARTS = ":restart"
STARTED_AGAIN = "\nPORTAL_ENDED=he started it again\n"
OPENED_ON = "MESSAGE=opened on "
# A row of the list over the command line once `:bu` is typed, which is a
# command that name could be and what it does, and a row of it once `:b `
# is, which is the second buffer by its address and its name.
COULD_BE = "buffers  lists"
FITS = "STEWRD  The Steward Keeps"
# The chosen cell's name as a row of a list says it.
CHOSEN_NAMED = "The Steward Keeps What Waits on Joel"
# What `:Looks` lists of the cell that needs him, which is the title of the
# page its session wants seen; the address Return on that row hands the
# desktop's opener, and the file the stand-in for the opener keeps each
# address in; what the row under the line says as the session is being told he saw it,
# the stand-in keeping no record of that; and what the list says once no session points at anything.
POINTED_AT = "The mirror's plan for the hour"
ITS_PAGE = "https://tern.example/mirror/plan"
PAGES = "pages-opened"
SAW_IT = "telling The Mirror Builds Every Hour you saw it"
# What the stand-in node is told so that cell wants its page seen once
# more, by an ask no node has; the key after Space that goes to the next
# cell that needs him; the keys that open what the look he came to points
# at; and how the row under the line says what they open, beside what it
# says of the look.
WANTS_AGAIN = "standing-in-wants-again"
TO_THE_NEXT = "n"
OPENS_ITS_LOOK = "gx"
OPENED_BY = f"g x opens {ITS_PAGE}"
# What `:Looks` lists of a session that needs nothing of him and says a look
# in its presence alone, which is the title of a file in his home; that
# file's name and what it says, words a desktop opens and runs none of; and
# what the row under the line says as that session is being told he saw it.
NOTED = "Notes on linking the rooms"
NOTES = "notes-on-the-rooms.md"
NOTES_SAY = "The first pair of rooms links. The second waits on its keys.\n"
SAW_THEM = "telling Rooms Link to Rooms you saw it"
# What `:Looks` lists of the session that runs on another machine, which is
# the title of a file there; the quest whose folder holds a copy of it on
# every machine, the file's place in that folder and what it says, as the
# stand-in node sums it; where the harness keeps each quest's folder under
# his home, and the portal its copies under the login's runtime folder;
# and what the row under the line says as that session is being told he saw it.
FROM_AFAR = "How the gate ran on its room"
ITS_QUEST = "QEST-20261204-RM5LNK"
ITS_PLACE = "attachments/the-gate-s-run.md"
AFAR_SAYS = "The gate ran on the room it built. Every check it names went green.\n"
QUEST_FOLDERS = ".local/share/pi/agentic-harness.pi/quest-workflow/quests"
COPIES = "portal/looks"
SAW_AFAR = "telling Gate on a Room, Run in the Sandbox It Builds you saw it"
# What `:Looks` lists of the session whose page asks him to pick an answer,
# which is that page's title; the row Return on it lists over its answers,
# which no other list holds; and what the row under the line says as
# that session is being told he picked the second.
ASKED = "Which room is keyed first"
OPENS_IT = "Open it"
# What its side says Return does on the row that opens it and on its second
# answer's row.
RETURN_OPENS = "Return: open it"
RETURN_PICKS = 'Return: pick "The second room"'
# What the last row of that side says while it holds more lines than it has
# rows for, after their count, and its first once it is paged on.
MORE_LINES = "more lines"
# The one word of that side wider than it is, an address forty steps deep
# as the stand-in says it, and how many of its steps may be read on no one
# row: a break falls in a step at most once a row, and the side is wider
# than a fifth of the word.
DEEP_STEPS = [f"step-{step:02}" for step in range(1, 41)]
DEEP = "https://tern.example/keys/" + "/".join(DEEP_STEPS)
BROKEN_IN = 4
LINES_ABOVE = "lines above"
PICKED_IT = 'telling Keys for Rooms, Cut by the Node you picked "The second room"'
# The address of the cell the fourth window is asked for, whose session's
# log is written here, and the title the stand-in node gives that cell; its
# name as the portal says it over a cell it has just opened;
# what reads a session's record; the whole of what the row under the line
# says while one is read, whose it is by its session's name, which is
# shorter than the sixty squares a name is cut at, and what goes back; a
# word only the second line its model wrote holds; and how the row of the cell's prompt
# reads while nothing typed has reached the cell.
RECORDED = "DRAWER"
ITS_OWN = "\u03c0 - A Drawer Draws in Time While Joel Types - core.nix"
ASKED_FOR = "A   D r a w e r   D r a w s   i n   T i m e   W h i l e   J o e l   T y p e s"
RECORDS = ":Record"
RECORD_SAYS = "record of A Drawer Draws in Time While Joel Types \u00b7 :q goes back"
ONE_HOLDS = "shadow"
UNTYPED = ">"
NO_LOOK = "no look has come from the node"
# The address of the cell the fifth window is asked for, the one the
# stand-in node says runs on another machine, and the title it gives that
# cell; the picture copied, which opens as a PNG does, holds every byte a
# file can and is longer than one piece of a crossing; where its file is
# written on that cell's machine, under its session's id, as the path typed
# at the cell's prompt says it; the rights it is left with, his account's
# alone; and what the journal is told as one is sent, which names the
# machine the stand-in node says that cell is on.
AFAR = "GATE01"
ITS_FAR = "\u03c0 - Gate on a Room, Run in the Sandbox It Builds - core.nix"
PICTURE = b"\x89PNG\r\n\x1a\n" + bytes(range(256)) * 400
# The folder is where the portal has a picture written on a cell's machine:
# nothing here makes a file by a name of its own choosing under it. Which
# folder of the machine's that one lies in is the crossing's own cases to
# hold; the walk holds that the path typed leads to the picture.
PASTED = re.compile(rf"(?:/[\w.-]+)+/pi-pasted/id-{AFAR}/pi-clipboard-[0-9a-f-]{{36}}\.png")
OWN = 0o600
SENDING = "\nPORTAL_SAID=sending the picture to wren\n"
# What the portal's line names the mode by while the keys are the cell's,
# and the word that heads the finder's list.
CELL = "INS"
FINDER = "Cells"
# The other keys his editor begins typing with on a line, each as it is typed.
TYPES = ("I", "A", "gi", "gI")
# The key beside the arrows his editor begins typing with, as i does; the
# one that turns a page on, as Ctrl+F does; and the two that go to a line's
# end and to its start, as $ and 0 do.
INSERT = ("-k", "Insert")
PAGE_DOWN = ("-k", "Next")
TO_THE_END = ("-k", "End")
TO_THE_START = ("-k", "Home")
# What the row under the line says after g and a of the oldest line's first
# letter, its number: his editor's own words for it.
ITS_LETTER = "<1>  49,  Hex 31,  Octal 061"
# That line's second word, which y and e copy, and what the cell's screen
# holds once p puts it: the word between the marks a paste in brackets
# opens and ends with, each escape said as the terminal echoes one.
ITS_WORD = "the"
PUT = "^[[200~the^[[201~"
# Every mode the portal's line names. Under the finder it names none.
NAMES = (NORMAL, TYPING, CELL, LETTERS, LINES)
# The list a level out names the list of what needs Joel by this, and in
# that list the stand-in node's one cell that needs him asks this.
NEEDING = "Needs you"
ASKS = "Which room does it run in?"
# What the list a level out says of its list of the cells that changed once
# the choice is on it, and in that list what its title counts and the names
# of the two cells a window showed before the turn each last took: the
# check says he saw those two at the year's start, before any turn the
# stand-in node says. The second's session has ended, so Return on
# it says this on the portal's line, and the list then counts the first alone.
CHANGED = "the cells you were in that took a turn since"
TWO = "2 of 2"
ONE = "1 of 1"
SINCE = "Rooms Link to Rooms"
ENDED = "An Old Room Nobody Has Opened"
GONE = "OLDONE has nothing to join"
SEEN = "ROOMS1 2026-01-01T09:00:00\nOLDONE 2026-01-01T09:00:00\n"
# What the list a level out says of its list of quests once the choice is
# on it, the id of the quest the cell that needs Joel works on, which that
# quest's preview says, and the address of the one more cell that works on
# it, which no row says but that cell's own.
QUESTS = "each hypha with a cell"
QUEST = "QEST-20261203-BLD7HR"
WITHIN = "DRAWER"
# A word he said to one of that quest's two cells, which neither goes by and
# a cell of another quest does; the row of what he said; and how the title
# counts that cell and that row, of the quest's two cells, the eight
# lines they say and the five the log of one of them holds, what he typed
# to it twice and the three lines its model wrote back.
LANE = "sandbox"
LANED = "you said  Run it in the sandbox"
OF_LANE = " 2 of 15"
# What the list a level out says of its list of receptors once the choice
# is on it, what the row of the stand-in node's receptor that fails ends in,
# and what the portal's line says of that receptor at Return.
RECEPTORS = "what takes in from outside"
BROUGHT = "5 today, 1 to you"
NOTHING = "nothing to open: mail@kestrel is a receptor"
# What the list a level out says of its list of what he said once the
# choice is on it, and the last word of the newest thing the stand-in node
# says he said, which no row has room for and its preview says whole.
SAID = "what you said to cells"
SPOKEN = "occupied"
# What the list a level out says of its search across what every cell says
# once the choice is on it; the row of the newest thing one of the stand-in
# node's cells says it did; a word two of its cells say they
# do now and no cell is named by; the end of what one of them does; what he
# said to the other and what that one murmured, which hold the word too;
# and how the title counts those two cells and their four rows, with the
# space before it since the count before the word ends as it does, and the
# row of what a cell murmured last. Before the word, a word of the
# fourth thing that cell did, which is older than the latest it lists, and
# how the title counts the rows shown of those held.
SEARCH = "what each cell says, asks, did, murmured"
LATELY = "merged    Link the Rooms a Pair at a Time  core.nix"
OLDER = "feat(rooms)"
LISTED = "37 of 44"
# How the title counts the cell he said the long thing to and that row of
# it, once its last word is typed; and a word of it past where the row is
# cut, which only the row's preview has room for.
PAIR = " 2 of 44"
WHOLE = "anything,"
AGAIN = "again"
SAYS_IT = "the first pair again"
HEARD = "you said  Cut the keys again"
SIX = " 6 of 44"
MURMURED = "murmured  Cut again, and handed to the rooms"
# The log pi would keep of one cell's session, by the folder pi names for
# where that cell works and the session's id at its name's end; what Joel
# typed to that cell in it and the two lines its model wrote back; a word
# they hold that nothing the node says does, which what a tool printed and
# what the model thought hold too; the rows of the two lines that hold it,
# and how the title counts those and their cell.
LOG = "--home-joel-src-core.nix--/2026-12-09T10-00-00-000Z_id-DRAWER.jsonl"
ASKED_IT = "Does the drawer still stutter over a long list?"
ANSWERED = ("It drew a thousand rows in nine milliseconds.", "The stutter was the shadow.")
WROTE = "stutter"
THOUGHT = "The stutter may be the shadow, or the list."
PRINTED = "bench: stutter 0 of 1000 frames"
# What else that log holds, a row of each other kind a record has: the
# moment he typed it, noon UTC, which is that day wherever the clock is less
# than twelve hours from UTC, as the walk's is, and the day its row says;
# what a call ran; what a call that failed printed; who said a message on the
# mesh and its row; a job that passed and one that failed, each as the
# harness reports it and as its row reads; and what a summary was made from,
# with its note. None holds a word the walk searches a record or the cells
# for, and the harness's own sentences are on no row.
TYPED_AT = 1_796_817_600_000
TYPED_ON = "Wed 9 Dec "
RAN = "cargo bench --bench drawer"
NO_FILE = "ENOENT: no such file or directory, open 'List.qml'"
PEER = (
    "Mesh message [1a2b3c4d] (fyi) from TERN42 to @DRAWER at 12:01:\n\n"
    "The list is drawn twice a frame.\n\nAn fyi: context only. No reply and no action."
)
PEER_ROW = "12:01 TERN42 fyi: The list is drawn twice a frame."
REPORTING = "[Automated message, no human input: background work is reporting.]"
PASSED = f"{REPORTING}\n\n[j1] cargo bench\n`cargo bench` exited 0 after 9 seconds.\n(no output)"
PASSED_ROW = "j1 `cargo bench` exited 0 after 9 seconds. (no output)"
FAILED = (
    f"{REPORTING}\n\n[j2] cargo test\n"
    "Failed. `cargo test` exited 101 after 3 seconds.\ntest result: FAILED. 1 failed"
)
FAILED_ROW = "j2 Failed. `cargo test` exited 101 after 3 seconds. test result: FAILED. 1 failed"
SUMMED_FROM = 123_456
SUMMED = "Compacted from 123,456 tokens"
OTHER_ROWS = (TYPED_ON, f"bash {RAN}", f"read {NO_FILE}", PEER_ROW, PASSED_ROW, FAILED_ROW, SUMMED)
# What he typed to that cell next, four minutes on, and what its model wrote
# back. The things he typed head a record's parts: its keys go from the first
# to this one past all that came of the first, and its list of parts counts
# the two, each said after the row of when it was typed. Neither line holds a
# word the walk searches a record or the cells for.
ASKED_NEXT = "Ship it on Friday then."
ANSWERED_NEXT = "Friday it is."
TYPED = f"you typed {ASKED_IT}"
WRITTEN = f"wrote     {ANSWERED[1]}"
TRIO = " 3 of 44"
# A word only a cell with no log on this machine wrote, whose lines the
# stand-in node answers a recall with as a reader on that cell's machine
# would; the rows of the newest line its model wrote and the one he typed,
# the row that counts the oldest with the two older the node says hold the
# word, and how the title counts those three, their cell and what the node
# answered among the rows held.
FAR_WORD = "knock"
FAR_WRITTEN = "wrote     It answered on the second knock."
FAR_TYPED = "you typed Knock twice on the far room"
FAR_OLDER = f"wrote     \u2026 and 3 older lines hold {FAR_WORD}"
FAR_ROWS = " 4 of 47"
# What the row he typed that word on ends in: of the seven cells with no log
# here, the six the stand-in node says unread, answering for the far one alone.
FAR_LEFT = "6 cells on other machines not searched"
# A word of the name of the one cell closed, which no later step stands on;
# what its row ends in; and how the line asks of it and says it is closing.
CLOSED = "Launcher"
ITS_ROW = "  LAUNCH"
CLOSE = "close The Launcher Finds"
CLOSING = "closing The Launcher Finds"
HAS_CLOSED = "closed The Launcher Finds"
# How the line says that cell is being brought back, where it opens, and
# that it is back.
BRINGING = "bringing The Launcher Finds"
RETURNS = "its row returns once it runs"
IS_BACK = " is back"
# A word of the name of a second cell closed, by a close of its own; what
# its row ends in; how the line says it closed; and how the line says of
# the two closes a count takes back at once that their cells are coming,
# and that they are back.
ALSO_CLOSED = "Steward"
ALSO_ROW = "  STEWRD"
ALSO_HAS_CLOSED = "closed The Steward Keeps"
BRINGING_BOTH = "bringing 2 cells back"
BOTH_RETURN = "their rows return once they run"
BOTH_BACK = "2 cells are back"
# How the line asks again of that second cell at a dot, as its close asked.
ALSO_CLOSE = "close The Steward Keeps"
# The first place the list of the portal's keys names, and what the key
# pressed there does; words of what the two keys that close the window do,
# and what the line says of the first of them at Return.
PLACED = "While the cell has the keys"
KEYED = "Take the keys from the cell"
CLOSES_BY = "leaving the cell"
CLOSES = "Close the window, leaving the cell running"
ONLY_READ = "nothing to open: Space w is pressed in Normal"
# The later of the two things the other cell murmured, and a word of the
# earlier, which is no row until a word of it is typed.
LATER = "murmured  The first pair is linked"
EARLIER = "Linking waits"
# What the outline's row says of the stand-in cell's two boxes, which is
# how his editor says a closed fold: how many rows, and the first's words.
# Then a word of the second box's first line, how the finder's title counts
# the parts that hold it, and that line as it's yanked, without the blanks
# the box is painted with.
FOLDED = "+-- 4 lines: Does the gate run on a room yet?"
WITHIN_IT = "room-7"
# What each of that run's two boxes reads closed by itself, as his editor
# says a fold nested in another.
TOLD = "+--- 1 line: Does the gate run on a room yet?"
DID = "+--- 2 lines: $ gate --on room-7"
NARROWED = "1 of 3"
WENT = "$ gate --on room-7"
# What V and y take once [ twice has gone from that line to the fold's
# first and ] twice, selecting, to the first line of the part under the
# fold: each line from the one to the other, without a box's blanks.
PARTED = [
    "Does the gate run on a room yet?",
    "",
    "$ gate --on room-7",
    "built the sandbox, ran 12 checks: all passed",
    "",
    "The gate runs on a room now. It builds the sandbox it will be judged in,",
]
# The oldest line the cell wrote, where [ twice goes from the fold, and the
# line ninety-nine under it, which has a window's rows over it and under.
OLDEST = "1  the gate reads the room and says what it found, line 1"
MIDWAY = "100  the gate reads the room and says what it found, line 100"
# The key of - as wtype names it, since - alone means what it is piped.
MINUS = ("-k", "minus")
# The realm the portal is told it's in, by which it finds the node's socket
# and keeps where he was.
REALM = "check"
# What kitty runs in place of a command: the words after the file named,
# and then how they ended written to that file, since kitty's own end says
# nothing of how its child's went.
ENDING = ("sh", "-c", '"$@"; echo "$?" > "$0"')
# Shift held around Escape, as wtype is told it.
SHIFT_ESCAPE = ("-M", "shift", "-k", "Escape", "-m", "shift")
# Shift held around the arrows down and up, the keys his editor's finder
# pages its preview by.
SHIFT_DOWN = ("-M", "shift", "-k", "Down", "-m", "shift")
SHIFT_UP = ("-M", "shift", "-k", "Up", "-m", "shift")
# Ctrl held around f, the key his editor turns a page on by.
CTRL_F = ("-M", "ctrl", "f", "-m", "ctrl")
# Ctrl held around e, the key his editor moves its window a line on by.
CTRL_E = ("-M", "ctrl", "e", "-m", "ctrl")
# Ctrl held around o, the key his editor goes back through its jumps by.
CTRL_O = ("-M", "ctrl", "o", "-m", "ctrl")
# Ctrl held around 6, the key his editor goes to the buffer before by, as
# a terminal says Ctrl+^ where no Shift is told beside it.
CTRL_6 = ("-M", "ctrl", "6", "-m", "ctrl")
# Ctrl held around v, the key a picture copied is pasted by.
CTRL_V = ("-M", "ctrl", "v", "-m", "ctrl")
# Ctrl held around u, the key his editor empties its command line by.
CTRL_U = ("-M", "ctrl", "u", "-m", "ctrl")
# How far in from the screen's corner the pointer goes, which is over the
# cell, and how far its wheel turns each way, in the dots a touchpad counts:
# a few of kitty's rows.
OVER = ("400", "300")
TURN = "60"
# Further than the screen is wide or high, which takes the pointer to its
# corner from wherever it was, and how far under a first click a second is:
# a few of kitty's rows too.
CORNER = ("-5000", "-5000")
LOWER = "72"
# A line the cell numbered, as V and y take it: its number, and the same
# number where the line ends.
NUMBERED = re.compile(r"(\d+)  the gate reads the room and says what it found, line \1")
# The cell's last line, as the window shows it.
NEWEST = "~/src/core.nix  opus  41%  38 cents"
# The lines his editor keeps over and under its cursor, as the view does.
MARGIN = 4


@dataclass(frozen=True)
class Desk:
    """What a run started and types at: the node, the kitty, and where that kitty listens."""

    node: subprocess.Popen[bytes]
    kitty: subprocess.Popen[bytes]
    listening: str

    def held(self, holds: Callable[[], bool], wrong: str, *, closing: bool = False) -> None:
        """Wait for a step to hold, saying what was there to read where it doesn't."""
        running = {"node": self.node} if closing else {"node": self.node, "kitty": self.kitty}
        until(
            holds,
            lambda: (
                f"{wrong}: niri's windows were titled {titles()}, the clipboard held "
                f"{clipboard()!r}, and kitty's screen read:\n{screen(self.listening)}"
            ),
            **running,
        )

    def opens(self, word: str) -> bool:
        """Say whether the window reads as in a mode.

        The portal's line names every mode but the finder's, Normal among them, and what
        is typed on the row under it is one mode to it whatever is typed. So a command
        being typed is told by that mode named over the row's colon, and every other mode
        by the name the line gives it. A window not drawn yet names none.
        """
        told = placed(self.listening)
        if word == COMMANDING:
            return mode(told[-2]) == TYPING and told[-1].startswith(COMMANDING)
        return mode(told[-2]) == word

    def shows(self, words: str) -> bool:
        """Say whether kitty's screen holds some words."""
        return words in screen(self.listening)

    def closed(self) -> None:
        """Take the keys from the cell, type `:q` and Return, and hold the window to going."""
        press("-k", "Escape")
        self.held(lambda: self.opens(NORMAL), "Escape hadn't given Normal")
        press(":q")
        self.held(lambda: ":q" in under(self.listening), "the line didn't hold the command typed")
        press("-k", "Return")
        self.held(lambda: not titles(), "the window stayed open after :q", closing=True)


def asked(*words: str) -> subprocess.CompletedProcess[bytes]:
    """Run a program to its end, or fail where it hasn't ended by the deadline."""
    try:
        return subprocess.run(words, capture_output=True, check=False, timeout=DEADLINE)
    except subprocess.TimeoutExpired:
        sys.exit(f"after {DEADLINE} s, {words[0]} hadn't answered {' '.join(words[1:])}")


def niri(*words: str) -> str:
    """Give what niri printed when asked or told these words."""
    said = asked("niri", "msg", *words)
    if said.returncode != 0:
        sys.exit(f"niri refused {' '.join(words)}: {said.stderr.decode()}")
    return said.stdout.decode()


def titles() -> list[str]:
    """Give the title of each window niri has open."""
    return [window.get("title") or "" for window in json.loads(niri("--json", "windows"))]


def clipboard() -> str:
    """Give the text on the desktop's clipboard, or none where it holds none, or no text."""
    said = asked("wl-paste", "--no-newline")
    try:
        return said.stdout.decode() if said.returncode == 0 else ""
    except UnicodeDecodeError:
        # A picture: a step that fails over one says the screen, not its bytes.
        return ""


def screen(listening: str) -> str:
    """Give the text on kitty's screen as kitty tells it, or none where it tells none."""
    said = asked("kitty", "@", "--to", listening, "get-text", "--extent", "screen")
    return said.stdout.decode() if said.returncode == 0 else ""


def copied() -> list[str]:
    """Give each line on the clipboard, without the blanks a box ends its rows in."""
    return [yanked.strip() for yanked in clipboard().splitlines()]


def sized(listening: str, across: str) -> int:
    """Give how many `lines` or `columns` kitty says its window has, or none where it says none."""
    said = asked("kitty", "@", "--to", listening, "ls")
    if said.returncode != 0:
        return 0
    desktop = json.loads(said.stdout)
    windows = (window for outer in desktop for tab in outer["tabs"] for window in tab["windows"])
    return next((window[across] for window in windows), 0)


def height(listening: str) -> int:
    """Give how many rows kitty says its window has, or none where it says nothing."""
    return sized(listening, "lines")


def placed(listening: str) -> list[str]:
    """Give each row of kitty's screen by its place, without the blanks a row ends in.

    A note under the portal's line may hold any words, so no word tells the two rows
    apart, and they are read by where they are: the last row but one and the last. `kitty @`
    drops the newlines its answer ends in, so the blank rows a screen ends in aren't told,
    and the row under the line is blank but for a moment. So what it tells is counted from
    the top, and the rows it left out are blank ones, up to as many as kitty says the window
    has. `counted` holds it to leaving out no others. Where kitty says no height no row has
    a place, and the line and the row under it are given as blank ones, which read as no mode.
    """
    told = [row.strip() for row in screen(listening).splitlines()]
    has = height(listening)
    return told + [""] * (has - len(told)) if has else ["", ""]


def under(listening: str) -> str:
    """Give the last row of kitty's screen: what's typed, a note, or nothing."""
    return placed(listening)[-1]


def line(listening: str) -> str:
    """Give the portal's line, the row over the last, which a note or what's typed is under."""
    return placed(listening)[-2]


def mode(line: str) -> str:
    """Give the mode a line opens with, the longest of the names it could be, or none.

    The mode opens the line, on the row's first square, and the line names no cell.
    """
    words = line.split()
    named = (name for name in NAMES if words[: len(name.split())] == name.split())
    return max(named, key=len, default="")


def counted(desk: Desk) -> None:
    """Hold kitty to telling every row of its screen once the last holds what's typed.

    A row is read by its place, which names the right row only where each row told is one
    row of the screen and none but blank ones at the end is left out. Kitty tells two rows
    as one where the first ran on into the second, and then every place after is a row off.
    """

    def counts() -> tuple[int, int]:
        return len(screen(desk.listening).splitlines()), height(desk.listening)

    def wrong() -> str:
        told, has = counts()
        return (
            f"kitty told {told} rows of a window it says has {has}, with the last row typed "
            f"on, so no row can be read by its place:\n{screen(desk.listening)}"
        )

    until(lambda: counts()[0] == counts()[1], wrong, node=desk.node, kitty=desk.kitty)


def sought(desk: Desk) -> None:
    """Type a search for words the cell printed, and hold the row under the line to it.

    It is the first thing a run types on kitty's last row, which is when kitty can be held
    to telling every row.
    """
    press(f"/{SOUGHT}")
    counted(desk)
    typed = f"/{SOUGHT}"
    desk.held(lambda: typed in under(desk.listening), "the line didn't hold the search typed")


def until(
    holds: Callable[[], bool],
    wrong: Callable[[], str],
    **running: subprocess.Popen[bytes],
) -> None:
    """Wait for something to hold, failing at the deadline or once a program it needs ended."""
    deadline = time.monotonic() + DEADLINE
    while not holds():
        for name, program in running.items():
            if program.poll() is not None:
                sys.exit(f"{name} ended with {program.returncode}, and {wrong()}")
        if time.monotonic() > deadline:
            sys.exit(f"after {DEADLINE} s, {wrong()}")
        time.sleep(LOOK)


def press(*keys: str) -> None:
    """Type what wtype is told, which reaches the window holding the keyboard."""
    said = asked("wtype", *keys)
    if said.returncode != 0:
        sys.exit(f"wtype refused {' '.join(keys)}: {said.stderr.decode()}")


def pointer(*words: str) -> None:
    """Move the pointer or turn its wheel as wlrctl is told, over whatever window is under it."""
    said = asked("wlrctl", "pointer", *words)
    if said.returncode != 0:
        sys.exit(f"wlrctl refused pointer {' '.join(words)}: {said.stderr.decode()}")


def shot(pictures: Path, name: str) -> None:
    """Write the screen to a picture, once two looks at it, one after the other, are the same."""
    deadline = time.monotonic() + DEADLINE
    last = b""
    while True:
        seen = asked("grim", "-")
        if seen.returncode != 0:
            sys.exit(f"grim couldn't picture the screen as {name}: {seen.stderr.decode()}")
        if seen.stdout == last:
            break
        if time.monotonic() > deadline:
            sys.exit(f"after {DEADLINE} s, the screen hadn't held still to be pictured as {name}")
        last = seen.stdout
        time.sleep(STILL)
    (pictures / f"{name}.png").write_bytes(last)


def glimpsed(desk: Desk, pictures: Path, name: str, words: str) -> None:
    """Picture the screen while it holds words that stand a moment, where a look is in time.

    A builder too busy to look within the moment fails nothing and keeps no picture: the
    picture is kept only where the words were read both before it and after.
    """
    deadline = time.monotonic() + MOMENT
    while not desk.shows(words):
        if time.monotonic() > deadline:
            print(f"{name}: not pictured, since no look came while the screen held {words!r}")
            return
        time.sleep(LOOK / 4)
    seen = asked("grim", "-")
    if seen.returncode != 0:
        sys.exit(f"grim couldn't picture the screen as {name}: {seen.stderr.decode()}")
    if desk.shows(words):
        (pictures / f"{name}.png").write_bytes(seen.stdout)
    else:
        print(f"{name}: not pictured, since {words!r} was gone by the time the picture was")


def widened(desk: Desk, pictures: Path) -> None:
    """Picture the window as it opened, half the screen wide, then at the screen's whole width.

    niri is told to open a window at half the screen, so the portal's line is
    pictured under the cell's own at that width as the window opens, in
    Normal, and at the whole width from here on. The line says nothing
    that reaches its right end here, so the window is held to the width
    kitty says it has grown to.
    """
    shot(pictures, "0-opened-at-half-the-screen")
    half = sized(desk.listening, "columns")
    niri("action", "maximize-column")
    # A width kitty didn't say is none, and no width is wider than that.
    desk.held(
        lambda: 0 < half < sized(desk.listening, "columns") and desk.opens(NORMAL),
        "the window hadn't grown to the screen's whole width with its line in Normal",
    )
    shot(pictures, "1-opened")


def narrowed(pictures: Path) -> None:
    """Picture the window at half the screen once more, the keys the window's by now."""
    niri("action", "set-column-width", "50%")
    shot(pictures, "29f-normal-at-half-the-screen")


def node_told(socket: Path, ask: str) -> None:
    """Tell the stand-in node something of itself, by an ask no node has, and hold it to a yes."""
    with sockets.socket(sockets.AF_UNIX) as node:
        node.settimeout(DEADLINE)
        node.connect(str(socket))
        node.sendall((json.dumps({"id": 1, "ask": ask}) + "\n").encode())
        said = json.loads(node.makefile("r").readline())
    if said.get(ask) is not True:
        sys.exit(f"the stand-in node answered {ask} with {said!r}")


def waited_for(desk: Desk, pictures: Path, socket: Path, title: str) -> None:
    """Hold a portal asked to wait, with no session here, to saying so until the node holds one."""
    desk.held(
        lambda: desk.shows(NONE_YET),
        "a portal asked to wait hadn't said it waits for a session the node doesn't hold yet",
    )
    if titles() == [title]:
        sys.exit(f"a window was titled {title!r} while the node held no session's cell")
    shot(pictures, "0-waits-for-a-session")
    node_told(socket, BEGUN)


def typed_into(desk: Desk, pictures: Path, socket: Path, cells: tuple[str, str]) -> None:
    """Type into the portal's window, holding it to each step and picturing each.

    `cells` are the titles of the cell it opens on and of the one chosen in it.
    """
    title, left = cells
    held, opens, shows = desk.held, desk.opens, desk.shows
    held(lambda: titles() == [title], f"no window was titled by the cell opened, {title!r}")
    held(lambda: not shows(NONE_YET), "a portal that opened still said it waits for a session")
    held(lambda: SOUGHT in screen(desk.listening), "the cell hadn't drawn what it printed")
    held(lambda: not shows(OPENED), "the name of the cell opened was still over its screen")
    held(lambda: opens(NORMAL), "the window hadn't opened with the keys its own, in Normal")
    widened(desk, pictures)
    by_the_wheel(desk, pictures)
    press("-k", "Escape")
    held(lambda: opens(NORMAL), "Escape hadn't given Normal")
    shot(pictures, "2-escape")
    sought(desk)
    press("-k", "Return")
    held(lambda: opens(NORMAL), "Return hadn't ended the search")
    shot(pictures, "3-slash-a-pattern-return")
    press("V")
    held(lambda: opens(LINES), "V hadn't selected whole lines")
    shot(pictures, "4-capital-v")
    press("y")
    held(lambda: clipboard() == YANKED, f"the line yanked, {YANKED!r}, wasn't on the clipboard")
    held(lambda: opens(NORMAL), "y hadn't gone back to Normal")
    shot(pictures, "5-y")
    to_a_line_s_end(desk, pictures)
    out_and_in(desk, pictures)
    through_the_keys(desk, pictures)
    through_the_outline(desk, pictures)
    from_part_to_part(desk, pictures)
    to_rows_of_the_view(desk, pictures)
    past_the_end(desk, pictures)
    through_folds(desk, pictures)
    through_his_looks(desk, pictures)
    to_a_cell_chosen(desk, pictures, left)
    by_the_next_key(desk, pictures, socket, title)
    press("i")
    held(lambda: opens(CELL), "i hadn't given the chosen cell the keys")
    away_and_back(desk, pictures)
    heard_by_the_cell(desk, pictures)
    press("-k", "Escape")
    held(lambda: opens(NORMAL), "Escape hadn't taken the keys from the chosen cell")
    by_each_key_that_types(desk)
    by_the_keys_beside_the_arrows(desk, pictures)
    among_buffers(desk, pictures, title, left)
    narrowed(pictures)
    desk.closed()


def to_a_cell_chosen(desk: Desk, pictures: Path, left: str) -> None:
    """Float the finder again and open the cell chosen in it, which the window names."""
    held, opens, shows = desk.held, desk.opens, desk.shows
    press(" ")
    press("f")
    held(lambda: shows(FINDER), "Space and f hadn't floated the finder again")
    press(CHOSEN)
    press("-k", "Return")
    glimpsed(desk, pictures, "28c-a-cell-chosen-is-named", LARGE)
    held(lambda: titles() == [left], f"no window was titled by the cell chosen, {left!r}")
    held(lambda: opens(NORMAL), "Return in the finder hadn't left the keys the window's")
    held(lambda: not shows(LARGE), "the chosen cell's name was still over its screen")
    shot(pictures, "29-a-cell-chosen")


def by_the_next_key(desk: Desk, pictures: Path, socket: Path, came_to: str) -> None:
    """Come by the key to the next cell that needs him to a look that asks only to be seen.

    The cell that needed him wants its page seen again, so the key comes to it
    from the cell he chose: the row under the line says the look, and nothing
    is handed to the opener until `g x` asks for it, after which its session
    is told he saw it. Ctrl and 6 then go back.
    """
    held, opens = desk.held, desk.opens
    pages = Path(os.environ["HOME"]) / PAGES
    left, handed = titles(), pages.read_text().splitlines()
    node_told(socket, WANTS_AGAIN)
    press(" ")
    press(TO_THE_NEXT)
    held(lambda: titles() == [came_to], "Space and n hadn't gone to the cell that needs him")

    def said() -> bool:
        row = under(desk.listening)
        return f"Look: {POINTED_AT}" in row and OPENED_BY in row

    held(
        said,
        "a look the next-cell key came to wasn't left said under the line, with the keys "
        "that open it and the page they open",
    )
    held(
        lambda: pages.read_text().splitlines() == handed,
        "coming to a look by the next-cell key handed it to the desktop's opener",
    )
    shot(pictures, "29a-next-came-to-a-look")
    press(OPENS_ITS_LOOK)
    held(
        lambda: pages.read_text().splitlines() == [*handed, ITS_PAGE],
        "g x hadn't handed the page of the look he came to, once, to the desktop's opener",
    )
    held(
        lambda: SAW_IT in under(desk.listening),
        "the session of a look g x opened wasn't told he saw it, or the row under the line "
        "didn't say so",
    )
    press(*CTRL_6)
    held(
        lambda: titles() == left and opens(NORMAL),
        "Ctrl and 6 hadn't gone back from the look's cell to the cell he chose",
    )


def through_his_looks(desk: Desk, pictures: Path) -> None:
    """List what cells point him at, open the page and each file, and hold each cell to being told.

    The page is a want's and each file a presence's alone, so each is answered
    by its own name; the page is the newest, so it is the row Return is on
    first, and the file of a session on another machine the oldest.
    """
    held, opens, shows = desk.held, desk.opens, desk.shows
    pages = Path(os.environ["HOME"]) / PAGES
    notes = Path(os.environ["HOME"]) / NOTES
    notes.write_text(NOTES_SAY)
    whole = Path(os.environ["HOME"]) / QUEST_FOLDERS / ITS_QUEST / ITS_PLACE
    whole.parent.mkdir(parents=True)
    whole.write_text(AFAR_SAYS)

    def handed() -> list[str]:
        return pages.read_text().splitlines() if pages.exists() else []

    press(":Looks")
    press("-k", "Return")
    held(lambda: shows(POINTED_AT), ":Looks hadn't listed the page the cell that needs him says")
    held(lambda: shows(NOTED), ":Looks hadn't listed the file a session's presence alone says")
    held(lambda: shows(FROM_AFAR), ":Looks hadn't listed the file a session elsewhere says")
    shot(pictures, "28c1-looks")
    press("-k", "Return")
    held(
        lambda: handed() == [ITS_PAGE],
        "Return on a look hadn't handed its page, once, to the desktop's opener",
    )
    held(
        lambda: SAW_IT in under(desk.listening),
        "the cell wasn't told he saw the page that opened, or the row under the line didn't say so",
    )
    held(
        lambda: shows(NOTED) and not shows(POINTED_AT),
        "a look its cell was told he saw was listed still, no key pressed, or the other had gone",
    )
    shot(pictures, "28c2-return-on-a-look")
    held(lambda: handed() == [ITS_PAGE], "a page was handed to the opener that he never asked for")
    press("-k", "Return")
    held(
        lambda: handed() == [ITS_PAGE, str(notes)],
        "Return on a file's look hadn't handed its whole path, once, to the desktop's opener",
    )
    held(
        lambda: SAW_THEM in under(desk.listening),
        "the session wasn't told he saw the file that opened, or the row under the line didn't say",
    )
    held(
        lambda: shows(FROM_AFAR) and not shows(NOTED),
        "a look a presence alone says was listed still, its session told, or the last had gone",
    )
    shot(pictures, "28c3-return-on-a-file-s-look")
    held(
        lambda: handed() == [ITS_PAGE, str(notes)],
        "something was handed to the opener that he never asked for",
    )
    a_file_from_afar(desk, pictures, handed)
    an_answer_picked(desk, pictures, handed)
    press(":q")
    press("-k", "Return")
    held(
        lambda: not shows(NO_LOOK) and opens(NORMAL),
        ":q and Return hadn't put the list of no looks away",
    )


def a_file_from_afar(desk: Desk, pictures: Path, handed: Callable[[], list[str]]) -> None:
    """Open the last look that asks only to be seen, a file afar, and hold the opener to its copy.

    The copy is the one `look-whole` makes out of the quest's folder under
    his home, which the walk wrote as the node's share would have brought it.
    """
    held, shows = desk.held, desk.shows
    before = handed()
    summed = hashlib.sha256(AFAR_SAYS.encode()).hexdigest()
    copy = Path(os.environ["XDG_RUNTIME_DIR"]) / COPIES / f"{summed}.md"
    press("-k", "Return")
    held(
        lambda: handed() == [*before, str(copy)],
        "Return on a file on another machine hadn't handed its copy, once, to the desktop's opener",
    )
    held(
        lambda: copy.read_text() == AFAR_SAYS,
        "the copy handed to the opener didn't say what the quest's folder here holds of the file",
    )
    held(
        lambda: SAW_AFAR in under(desk.listening),
        "the session wasn't told he saw the file a copy opened, or the row under didn't say so",
    )
    held(
        lambda: shows(ASKED) and not shows(FROM_AFAR),
        "a look opened by its copy was listed still, its session told, or the last had gone",
    )
    shot(pictures, "28c4-return-on-a-file-from-afar")
    held(
        lambda: handed() == [*before, str(copy)],
        "something was handed to the opener that he never asked for",
    )


def an_answer_picked(desk: Desk, pictures: Path, handed: Callable[[], list[str]]) -> None:
    """Go in to the one look left, which offers answers, leave it, and pick its second.

    Return on its row tells its session nothing: it lists the answers under
    a row that opens the page, so leaving by `-` leaves the look listed.
    """
    held, shows = desk.held, desk.shows
    before = handed()

    def broken() -> bool:
        # Cut at the side's edge or shortened in its middle, the word
        # would be one row that says fewer than half of its steps.
        drawn = screen(desk.listening)
        whole = sum(step in drawn for step in DEEP_STEPS)
        return DEEP not in drawn and whole >= len(DEEP_STEPS) - BROKEN_IN

    press("-k", "Return")
    held(lambda: shows(OPENS_IT), "Return on a look that offers answers hadn't listed them")
    held(
        broken,
        "a word wider than a look's side wasn't broken across rows with every step of it said",
    )
    shot(pictures, "28c5-a-look-s-answers")
    press(*MINUS)
    held(
        lambda: shows(ASKED) and not shows(OPENS_IT),
        "- hadn't put the list of looks back with the look he left still in it",
    )
    press("-k", "Return")
    held(lambda: shows(OPENS_IT), "Return hadn't listed the look's answers a second time")
    held(
        lambda: shows(MORE_LINES) and not shows(LINES_ABOVE) and not shows(RETURN_OPENS),
        "a side that says more than its rows hold didn't count the lines under them at its top",
    )
    press(*SHIFT_DOWN)
    held(
        lambda: shows(LINES_ABOVE) and shows(RETURN_OPENS),
        "Shift+Down hadn't paged a look's side on to where it says Return opens it",
    )
    held(lambda: shows(OPENS_IT), "paging a look's side moved the list beside it")
    shot(pictures, "28c5a-a-look-s-side-paged")
    press(*SHIFT_UP)
    held(
        lambda: shows(MORE_LINES) and not shows(LINES_ABOVE),
        "Shift+Up hadn't paged a look's side back to its top",
    )
    press(*SHIFT_DOWN)
    held(lambda: shows(LINES_ABOVE), "Shift+Down hadn't paged a look's side on a second time")
    press("jj")
    held(
        lambda: not shows(LINES_ABOVE),
        "the side of a row he came to didn't begin at its top",
    )
    press(*SHIFT_DOWN)
    held(
        lambda: shows(RETURN_PICKS) and not shows(RETURN_OPENS),
        "on an answer's row the look's side, paged on, didn't say Return picks that answer",
    )
    press("-k", "Return")
    held(
        lambda: PICKED_IT in under(desk.listening),
        "the session wasn't told the answer he picked, or the row under the line didn't say so",
    )
    held(
        lambda: shows(NO_LOOK) and not shows(ASKED),
        "a look whose answer he picked was listed still once its session was told",
    )
    shot(pictures, "28c6-an-answer-picked")
    held(lambda: handed() == before, "picking an answer handed something to the opener")


def to_a_line_s_end(desk: Desk, pictures: Path) -> None:
    """Copy a line from its second word with its end, then whole for a register."""
    held, opens = desk.held, desk.opens
    press("wv$")
    held(lambda: opens(LETTERS), "w, v and $ hadn't selected letters")
    shot(pictures, "5a-w-v-dollar")
    press("y")
    held(
        lambda: clipboard() == TO_ITS_END,
        f"the line's rest with its end, {TO_ITS_END!r}, wasn't on the clipboard",
    )
    held(lambda: opens(NORMAL), "y hadn't gone back to Normal")
    press('"+yy')
    held(
        lambda: clipboard() == YANKED,
        f"the line copied for a register, {YANKED!r}, wasn't on the clipboard",
    )
    press("0")


def listed_as_buffers(desk: Desk) -> None:
    """List the two cells opened at :ls, the one shown and the one shown before it."""
    press(":ls")
    press("-k", "Return")
    desk.held(
        lambda: desk.shows(BUFFERS) and desk.shows(SHOWN) and desk.shows(ALTERNATE),
        ":ls hadn't listed the two cells opened as his editor lists two buffers",
    )


def by_what_fits(desk: Desk, pictures: Path) -> None:
    """List what a command's name could be as it's typed, and the buffers after `:b`.

    And hold the line to saying of the cells what Normal's says while a command is typed.
    """
    held, shows = desk.held, desk.shows
    press(":bu")
    held(lambda: shows(COULD_BE), "a name typed after : hadn't listed the commands it could be")
    shot(pictures, "29c3-commands-listed")
    press("-k", "Escape")
    held(lambda: not shows(COULD_BE), "the list of commands outlived the line it was over")
    press(":b ")
    held(lambda: shows(FITS), ":b and a space hadn't listed the buffers a name could be")
    shot(pictures, "29c4-buffers-listed")
    press("-k", "Escape")
    held(lambda: not shows(FITS), "the list of buffers outlived the line it was over")
    held(lambda: desk.opens(NORMAL), "Escape on the command line hadn't given Normal")
    # While a command is typed the line says of the cells what it says
    # in Normal, with the mode it names the one thing changed.
    in_normal = line(desk.listening).split()
    of_cells = [TYPING if word == NORMAL else word for word in in_normal]
    press(":")
    held(lambda: under(desk.listening) == ":", ": hadn't opened the command line")
    said = "the line said otherwise of the cells while a command was typed than in Normal"
    held(lambda: desk.opens(COMMANDING) and line(desk.listening).split() == of_cells, said)
    shot(pictures, "29c5-nothing-typed")
    press("-k", "Escape")
    held(lambda: desk.opens(NORMAL), "Escape on an empty command line hadn't given Normal")


def among_buffers(desk: Desk, pictures: Path, title: str, left: str) -> None:
    """Go back a buffer, list the two, leave the list and come back, unlist one and browse.

    And go to the last buffer and the first between, by his editor's keys for them.
    """
    held, opens, shows = desk.held, desk.opens, desk.shows
    press(BEFORE)
    held(lambda: titles() == [title], "[ and b hadn't opened the buffer before the chosen cell's")
    shot(pictures, "29b-bracket-b")
    listed_as_buffers(desk)
    shot(pictures, "29c-ls")
    press(*CTRL_6)
    held(lambda: titles() == [left], "Ctrl and 6 over :ls hadn't opened the cell shown before")
    held(lambda: not shows(BUFFERS), "the list of buffers floated still over the cell opened")
    held(lambda: opens(NORMAL), "Ctrl and 6 over :ls hadn't left the keys the window's")
    shot(pictures, "29c1-ctrl-6-over-ls")
    press(*CTRL_6)
    held(lambda: titles() == [title], "Ctrl and 6 hadn't come back to the buffer left")
    press(TO_THE_LAST)
    held(lambda: titles() == [left], "] and B hadn't opened the last buffer, the chosen cell's")
    shot(pictures, "29c2-bracket-capital-b")
    press(TO_THE_FIRST)
    held(lambda: titles() == [title], "[ and B hadn't opened the first buffer")
    by_what_fits(desk, pictures)
    listed_as_buffers(desk)
    press(UNLISTS)
    held(lambda: shows(UNLISTED), "j, d and d hadn't said the second buffer taken off the list")
    held(lambda: not shows(ALTERNATE), "the buffer taken off the list was listed still")
    shot(pictures, "29d-bd")
    press(":Ex")
    press("-k", "Return")
    held(
        lambda: shows(FINDER) and shows(CHOSEN_NAMED) and not shows(BUFFERS),
        ":Ex hadn't listed every cell, the one taken off the list of buffers among them",
    )
    shot(pictures, "29e-explore")
    press(":q")
    press("-k", "Return")
    held(lambda: not shows(CHOSEN_NAMED), ":q and Return hadn't put the list of every cell away")
    held(lambda: opens(NORMAL), "the list put away hadn't left Normal")


def said_shown() -> list[str]:
    """Give the cell each running portal says its window shows, under a terminal's name."""
    folder = Path(os.environ["XDG_RUNTIME_DIR"]) / "portal" / "shows"
    cells = []
    for file in folder.glob("kitty-*"):
        # As the shell reads one: two words and a newline, the second a
        # process whose program is the portal.
        said = file.read_text() if re.fullmatch(r"kitty-\d+", file.name) else ""
        cell, _, pid = said.removesuffix("\n").partition(" ")
        program = Path("/proc") / pid / "comm"
        if pid.isdigit() and program.exists() and program.read_text() == "portal\n":
            cells.append(cell)
    return cells


def away_and_back(desk: Desk, pictures: Path) -> None:
    """Take the desktop's focus from the window and give it back, which names its cell again."""
    held, opens, shows = desk.held, desk.opens, desk.shows
    held(lambda: len(said_shown()) == 1, "the portal with the focus said no cell shown")
    niri("action", "focus-workspace-down")
    held(lambda: not said_shown(), "the portal still said its cell with the focus gone")
    niri("action", "focus-workspace-up")
    held(lambda: len(said_shown()) == 1, "the portal come back to said no cell shown")
    glimpsed(desk, pictures, "29-focus-come-back", LARGE)
    held(lambda: not shows(LARGE), "the cell's name was still over it once he had come back")
    held(lambda: opens(CELL), "the keys weren't the cell's once he had come back to its window")


def heard_by_the_cell(desk: Desk, pictures: Path) -> None:
    """Press two keys that are the cell's, each held to what the cell echoes of it."""
    held, opens, shows = desk.held, desk.opens, desk.shows
    press(*PAGE_UP)
    held(lambda: shows(PAGED), "Page Up hadn't reached the cell as kitty spells it, ended once")
    shot(pictures, "29a-page-up")
    press(*SHIFT_ESCAPE)
    held(lambda: shows(ESCAPED), "Shift+Escape hadn't reached the cell as Escape alone")
    held(lambda: opens(CELL), "Shift+Escape had taken the keys from the cell")
    shot(pictures, "29aa-shift-escape-is-the-cells")


def by_each_key_that_types(desk: Desk) -> None:
    """Give the cell the keys by each other key his editor types with, Escape between."""
    held, opens = desk.held, desk.opens
    for keys in TYPES:
        for key in keys:
            press(key)
        held(lambda: opens(CELL), f"{keys} hadn't given the chosen cell the keys")
        press("-k", "Escape")
        held(lambda: opens(NORMAL), f"Escape hadn't taken the keys back after {keys}")


def by_the_keys_beside_the_arrows(desk: Desk, pictures: Path) -> None:
    """Press the keys beside the arrows, each held to the letter his editor reads it as.

    Then say the letter under the cursor by g and a, and put a word copied into the
    cell by p.
    """
    held, opens = desk.held, desk.opens

    def rows() -> list[str]:
        return [row.strip() for row in screen(desk.listening).splitlines()[:-1]]

    def oldest() -> bool:
        return rows()[:1] == [OLDEST]

    press(*INSERT)
    held(lambda: opens(CELL), "Insert hadn't given the chosen cell the keys")
    press("-k", "Escape")
    held(lambda: opens(NORMAL), "Escape hadn't taken the keys back after Insert")
    press("gg")
    held(oldest, "g twice hadn't brought the chosen cell's view to its oldest line")
    # A page on is two rows short of the view, as Ctrl+F's is: the oldest
    # line first, the page begins on the line two short of the view's rows.
    press(*PAGE_DOWN)
    held(
        lambda: rows()[0].startswith(f"{len(rows()) - 1}  "),
        "Page Down hadn't turned a page, two rows short",
    )
    press(*PAGE_UP)
    held(oldest, "Page Up hadn't turned the page back to the oldest line")
    shot(pictures, "29ab-page-down-page-up")
    press("gg", *TO_THE_END, "y", *TO_THE_START)
    held(
        lambda: copied() == [OLDEST.removesuffix(" 1")],
        "End, then y and Home, hadn't copied the oldest line but its last letter",
    )
    press("y", *TO_THE_END)
    held(lambda: copied() == [OLDEST], "y and End hadn't copied the oldest line to its end")
    press("wga")
    held(
        lambda: under(desk.listening) == ITS_LETTER,
        "w, g and a hadn't said the letter under the cursor and its number",
    )
    shot(pictures, "29ac-g-a")
    press("wye")
    held(lambda: clipboard() == ITS_WORD, "w, y and e hadn't copied the line's second word")
    # What p puts is typed where the cell's cursor is, under the view, which
    # stays on what he reads: G then shows it. A row the cell's terminal
    # broke it over is read as one.
    press("p")
    press("G")
    held(
        lambda: PUT in screen(desk.listening).replace("\n", ""),
        "p hadn't put the word copied into the cell as a paste",
    )
    held(lambda: opens(NORMAL), "p had taken the keys from the window")
    shot(pictures, "29ad-p")


def by_the_wheel(desk: Desk, pictures: Path) -> None:
    """Turn the wheel back over the cell's lines and on again, and give the cell the keys."""
    held, opens, shows = desk.held, desk.opens, desk.shows
    pointer("move", *OVER)
    pointer("scroll", f"-{TURN}", "0")
    held(lambda: opens(NORMAL), "the wheel turned back hadn't taken the keys to read by")
    held(lambda: not shows(NEWEST), "the wheel turned back hadn't scrolled the newest line away")
    shot(pictures, "1a-the-wheel-turned-back")
    pointer("scroll", TURN, "0")
    held(lambda: shows(NEWEST), "the wheel turned on hadn't scrolled to the newest line again")
    shot(pictures, "1b-the-wheel-turned-on")
    by_a_click(desk, pictures)
    press("i")
    held(lambda: opens(CELL), "i hadn't given the cell the keys")


def clicked_on() -> int:
    """Give the number of the cell's line on the clipboard, or 0 where none it numbered is."""
    numbered = NUMBERED.fullmatch(clipboard().strip())
    return int(numbered.group(1)) if numbered else 0


def by_a_click(desk: Desk, pictures: Path) -> None:
    """Click on a line the cell numbered and on one lower, and yank the line under each."""
    held, opens = desk.held, desk.opens
    pointer("move", *CORNER)
    pointer("move", *OVER)
    pointer("click")
    press("V")
    held(lambda: opens(LINES), "V hadn't selected the line clicked on")
    shot(pictures, "1c-a-click-capital-v")
    press("y")
    held(lambda: clicked_on() > 0, "the line clicked on, one the cell numbered, wasn't yanked")
    first = clicked_on()
    pointer("move", "0", LOWER)
    pointer("click")
    press("V")
    held(lambda: opens(LINES), "V hadn't selected the line of the click lower down")
    shot(pictures, "1d-a-click-lower-capital-v")
    press("y")
    held(lambda: clicked_on() > first, f"a click lower than line {first}'s hadn't gone under it")
    held(lambda: opens(NORMAL), "y hadn't gone back to Normal")


def through_the_keys(desk: Desk, pictures: Path) -> None:
    """List the portal's own keys each way, find two by what they do, and open none."""
    held, opens, shows = desk.held, desk.opens, desk.shows
    press("-k", "F1")
    held(
        lambda: shows(PLACED) and shows(KEYED),
        "F1 hadn't listed the portal's keys under where each works",
    )
    shot(pictures, "17i-f1")
    press(f"/{CLOSES_BY}")
    held(
        lambda: shows(CLOSES) and not shows(PLACED),
        "words of what a key does hadn't found the keys that do it, and no other place",
    )
    shot(pictures, "17j-slash-its-words")
    press("-k", "Escape")
    press("j")
    press("-k", "Return")
    held(lambda: shows(ONLY_READ), "Return on a key hadn't said it opens nothing")
    shot(pictures, "17k-escape-j-return")
    press(":q")
    press("-k", "Return")
    held(lambda: not shows(CLOSES), ":q and Return hadn't put the list of keys away")
    held(lambda: opens(NORMAL), "the list of keys put away hadn't left Normal")
    press(" ")
    press("?")
    held(lambda: shows(PLACED), "Space and ? hadn't listed the portal's keys")
    shot(pictures, "17l-space-question-mark")
    press("ZZ")
    held(lambda: not shows(PLACED), "Z twice hadn't put the list of keys away")
    press(":help")
    press("-k", "Return")
    held(lambda: shows(PLACED), ":help and Return hadn't listed the portal's keys")
    press(":q")
    press("-k", "Return")
    held(lambda: not shows(PLACED), ":q and Return hadn't put the list away again")
    held(lambda: opens(NORMAL), "the list put away again hadn't left Normal")


def through_the_outline(desk: Desk, pictures: Path) -> None:
    """List the parts of the cell's screen, find one by a word in it, and go to that line."""
    held, opens, shows = desk.held, desk.opens, desk.shows
    press("gO")
    held(lambda: shows(FOLDED), "g and O hadn't listed the cell's boxes as one fold")
    shot(pictures, "18-g-capital-o")
    press(f"/{WITHIN_IT}")
    held(lambda: shows(NARROWED), "a word of a box hadn't found the one part that holds it")
    shot(pictures, "19-slash-a-word")
    press("-k", "Return")
    held(lambda: not shows(FOLDED), "Return on a part hadn't put the outline away")
    held(lambda: opens(NORMAL), "the outline put away hadn't left Normal")
    press("V")
    held(lambda: opens(LINES), "V hadn't selected the line gone to")
    press("y")
    held(lambda: clipboard().strip() == WENT, f"the line gone to, {WENT!r}, wasn't yanked")
    held(lambda: opens(NORMAL), "y hadn't gone back to Normal")
    shot(pictures, "20-return-capital-v-y")


def from_part_to_part(desk: Desk, pictures: Path) -> None:
    """Go back to the start of the fold he is in, and select on to the part under it."""
    held, opens = desk.held, desk.opens
    press("[[")
    press("V")
    held(lambda: opens(LINES), "V hadn't selected the line [ twice went to")
    press("]]")
    shot(pictures, "21-brackets-back-capital-v-brackets-on")
    press("y")
    held(lambda: copied() == PARTED, f"the lines from part to part, {PARTED!r}, weren't yanked")
    held(lambda: opens(NORMAL), "y hadn't gone back to Normal")


def to_a_mark_s_line(
    desk: Desk, pictures: Path, oldest: Callable[[], bool], midway: Callable[[], bool]
) -> None:
    """Copy from the oldest line to the one a mark names midway, and go back to that one.

    After y, a quote and the mark's letter copy every line from the cursor's to
    the mark's, whole, and the cursor stays on the earlier of the two.
    """
    press("gg")
    desk.held(oldest, "g twice hadn't brought the view to the oldest line to copy from")
    press("y'a")
    desk.held(
        lambda: (copied()[:1], copied()[-1:]) == ([OLDEST], [MIDWAY]),
        "y, a quote and the letter hadn't copied from the oldest line to the one m named",
    )
    shot(pictures, "22b-y-to-a-mark")
    press("'a")
    desk.held(midway, "a quote and the letter hadn't gone back to the line named, after a copy")
    by_the_arrows(desk, pictures, midway)


def by_the_arrows(desk: Desk, pictures: Path, midway: Callable[[], bool]) -> None:
    """Move by the arrows as by the letters each is, and copy by one after y.

    Up goes to the line over the one midway, where y before Down copies it and
    the one midway as y and j do, and Down comes back to the line midway.
    """
    press("-k", "Up", "y", "-k", "Down")
    desk.held(
        lambda: copied() == [MIDWAY.replace("100", "99"), MIDWAY],
        "Up, then y and Down, hadn't copied the line over the one midway and that one",
    )
    shot(pictures, "22c-y-by-an-arrow")
    press("-k", "Down", "yy")
    desk.held(lambda: copied() == [MIDWAY], "Down hadn't come back to the line midway")
    desk.held(midway, "the arrows had moved the view from the line midway")


def to_rows_of_the_view(desk: Desk, pictures: Path) -> None:
    """Go down from the oldest line to one midway, put it first, between and last, and page on.

    On the way, go to the oldest line and back through the places jumped from.
    """
    held, opens = desk.held, desk.opens

    def rows() -> list[str]:
        return [row.strip() for row in screen(desk.listening).splitlines()[:-1]]

    def at(row: int) -> bool:
        shown = rows()
        return MIDWAY in shown and shown.index(MIDWAY) == row % len(shown)

    def midway() -> bool:
        # Of an even count of rows the lower middle row or the upper, by how
        # far under the view the line was, as his editor's window has it.
        return at(len(rows()) // 2) or at((len(rows()) - 1) // 2)

    def oldest() -> bool:
        return rows()[:1] == [OLDEST]

    press("[[")
    held(oldest, "[ twice hadn't brought the view to the oldest line")
    press("99j")
    held(midway, "99 and j hadn't brought a line far under the view midway")
    shot(pictures, "22-brackets-back-99-j")
    # The oldest line again is a jump, and so is going back from it: the
    # places jumped from are gone back through and on as his editor's are.
    press("gg")
    held(oldest, "g twice hadn't brought the view to the oldest line")
    press("''")
    held(midway, "the mark's key twice hadn't gone back to the line g twice left")
    press(*CTRL_O)
    held(oldest, "Ctrl+O hadn't gone back to the oldest line")
    press("-k", "Tab")
    held(midway, "Tab hadn't gone on again to the line Ctrl+O went back from")
    shot(pictures, "22a-jumps-back-and-on")
    # A mark of his own names that line, and is gone back to by its letter.
    press("ma")
    press("gg")
    held(oldest, "g twice hadn't brought the view to the oldest line after a mark")
    press("'a")
    held(midway, "a quote and the letter hadn't gone back to the line m named by it")
    to_a_mark_s_line(desk, pictures, oldest, midway)
    press("zt")
    held(lambda: at(MARGIN), "z and t hadn't put the cursor's line first but for his margin")
    shot(pictures, "23-z-t")
    press("zz")
    held(lambda: at((len(rows()) - 1) // 2), "z twice hadn't put the cursor's line in the middle")
    press("zb")
    held(lambda: at(-1 - MARGIN), "z and b hadn't put the cursor's line last but for his margin")
    press("j")
    held(lambda: at(-2 - MARGIN), "j hadn't taken the view a line on to keep his margin under it")
    shot(pictures, "24-z-z-z-b-j")
    # A page on is two rows short of the view, the cursor his margin under
    # its first row: the hundredth line is a row more than that margin over
    # the last row, so the page begins the margin under it.
    paged = 100 + MARGIN
    press(*CTRL_F)
    held(lambda: rows()[0].startswith(f"{paged}  "), "Ctrl+F hadn't turned a page, two rows short")
    press("V")
    held(lambda: opens(LINES), "V hadn't selected the line Ctrl+F left the cursor on")
    press("y")
    held(
        lambda: clipboard().lstrip().startswith(f"{paged + MARGIN}  "),
        "Ctrl+F hadn't left the cursor his margin under the view's first row",
    )
    held(lambda: opens(NORMAL), "y hadn't gone back to Normal")
    shot(pictures, "25-ctrl-f-capital-v-y")


def past_the_end(desk: Desk, pictures: Path) -> None:
    """Put the cell's last line first, go a line on past it, and fill the window again."""
    held = desk.held

    def rows() -> list[str]:
        return [row.strip() for row in screen(desk.listening).splitlines()[:-1]]

    def last_at(row: int) -> bool:
        """Say whether the cell's last line is on that row, with nothing under it."""
        shown = rows()
        return shown[row:] == [NEWEST] + [""] * (len(shown) - row - 1)

    press("G")
    held(lambda: last_at(len(rows()) - 1), "G hadn't filled the window to the cell's last line")
    press("zt")
    held(
        lambda: last_at(MARGIN),
        "z and t on the last line hadn't put it first but for his margin, over rows of nothing",
    )
    shot(pictures, "25a-capital-g-z-t")
    press(*CTRL_E)
    held(lambda: last_at(MARGIN - 1), "Ctrl+E hadn't taken the view a line on past the end")
    press("zb")
    held(lambda: last_at(len(rows()) - 1), "z and b hadn't filled the window again")


def through_folds(desk: Desk, pictures: Path) -> None:
    """Close every fold of the cell's screen where it is, search into one, and turn it about."""
    held, opens, shows = desk.held, desk.opens, desk.shows

    def folded() -> bool:
        return shows(FOLDED) and not shows(WENT)

    def unfolded() -> bool:
        return shows(WENT) and not shows(FOLDED)

    def first() -> int:
        """Give the number of the line on the view's first row, or none where it has none."""
        word = screen(desk.listening).split(maxsplit=1)[:1]
        return int(word[0]) if word and word[0].isdigit() else 0

    press("G")
    held(unfolded, "G hadn't brought the view to the cell's boxes, drawn as it drew them")
    over = first()
    press("zM")
    held(folded, "z and M hadn't closed the cell's boxes into one row where they are")
    # The fold's four lines are one row, and the view is on the cell's
    # newest: the three rows that leaves are filled from over it.
    held(lambda: first() == over - 3, "the rows a closed fold left weren't filled from over it")
    shot(pictures, "26-capital-g-z-capital-m")
    press(f"/{WITHIN_IT}")
    press("-k", "Return")
    held(unfolded, "a search that found a word in a closed fold hadn't opened it")
    held(lambda: not shows(DID), "a search hadn't opened the box its word is in")
    held(lambda: shows(TOLD), "the box beside the one the word is in wasn't closed still")
    held(lambda: opens(NORMAL), "Return hadn't ended the search into the fold")
    shot(pictures, "27-slash-a-word-return")
    press("za")
    held(
        lambda: shows(DID) and shows(TOLD) and not shows(FOLDED),
        "z and a hadn't closed the box the cursor is in, and that alone",
    )
    shot(pictures, "28-z-a")
    press("zc")
    held(folded, "z and c on a closed box hadn't closed the run it's in")
    shot(pictures, "28a-z-c")
    # A selection on the closed fold holds its four lines, and copies them.
    press("V")
    held(
        lambda: opens(LINES) and "4 lines" in line(desk.listening),
        "V on a closed fold hadn't selected the four lines it holds",
    )
    shot(pictures, "28b-capital-v")
    press("y")
    held(lambda: copied() == PARTED[:4], f"the fold's lines, {PARTED[:4]!r}, weren't yanked whole")
    held(lambda: opens(NORMAL) and folded(), "y hadn't gone back to Normal, the fold closed still")
    press("zR")
    held(unfolded, "z and R hadn't opened every fold again")


def through_what_changed(desk: Desk, pictures: Path) -> None:
    """Go out and in to the cells that changed, ask for the one that ended, and go in again."""
    held, shows = desk.held, desk.shows
    press(*MINUS)
    press("j")
    held(lambda: shows(CHANGED), "- and j hadn't come out and gone on to the list of what changed")
    press("-k", "Return")
    held(
        lambda: shows(SINCE) and shows(ENDED) and shows(TWO),
        "Return hadn't gone in to the two cells he was in that took a turn since",
    )
    shot(pictures, "10-minus-j-return")
    press("j")
    press("-k", "Return")
    held(lambda: shows(GONE), "Return on a cell that ended hadn't said it has nothing to join")
    shot(pictures, "11-j-return")
    # He was told there's no more of it to show, so it has changed no more.
    press(" ")
    press("f")
    held(lambda: shows(FINDER), "Space and f hadn't floated the finder after a cell was refused")
    press("-k", "Escape")
    press(*MINUS)
    press("j")
    press("j")
    press("-k", "Return")
    held(
        lambda: shows(SINCE) and shows(ONE) and not shows(ENDED),
        "the cell that ended was still listed as changed once he had asked for it",
    )
    shot(pictures, "12-space-f-minus-j-j-return")


def out_and_in(desk: Desk, pictures: Path) -> None:
    """Float the finder and go through what it lists, picturing each step, and put it away."""
    held, opens, shows = desk.held, desk.opens, desk.shows

    def rows() -> list[str]:
        return screen(desk.listening).splitlines()

    press(" ")
    press("f")
    held(lambda: shows(DOES[0]), "the finder hadn't said what its chosen cell does now")
    held(
        lambda: any(all(said in row for said in AGED) for row in rows()),
        "no row said how long ago its cell took a turn",
    )
    shot(pictures, "6-space-f")
    held(lambda: shows(DOES[1]), "the finder hadn't followed its chosen cell with no key pressed")
    shot(pictures, "7-no-key-pressed")
    press("-k", "Escape")
    rows_copied(desk, pictures)
    press(*MINUS)
    held(lambda: shows(NEEDING), "- in the finder's list hadn't gone out to what it lists")
    shot(pictures, "8-minus")
    press("j")
    press("-k", "Return")
    held(lambda: shows(ASKS), "Return hadn't gone in to the cells that need him and what each asks")
    shot(pictures, "9-j-return")
    through_what_changed(desk, pictures)
    press(*MINUS)
    press("j")
    held(lambda: shows(QUESTS), "- and j hadn't come out and gone on to the list of quests")
    press("-k", "Return")
    held(lambda: shows(QUEST), "Return hadn't gone in to the quests, the first the one needing him")
    shot(pictures, "13-minus-j-return")
    press("-k", "Return")
    held(
        lambda: shows(WITHIN) and not shows(QUEST),
        "Return on a quest hadn't gone in to the cells that work on it",
    )
    shot(pictures, "14-return")
    press(f"/{LANE}")
    held(
        lambda: shows(LANED) and shows(OF_LANE),
        "a word typed over a quest's cells hadn't found what one was told, under it alone",
    )
    shot(pictures, "14a-slash-a-word")
    press("-k", "Escape")
    to_the_receptors(desk, pictures)
    to_what_he_said(desk, pictures)
    across_what_cells_say(desk, pictures)
    across_what_a_far_cell_wrote(desk, pictures)
    a_cell_closed(desk, pictures)
    two_closes_taken_back(desk, pictures)
    a_close_asked_again(desk, pictures)
    press(":q")
    press("-k", "Return")
    held(lambda: not shows(SAYS_IT), ":q and Return hadn't put the finder away")
    held(lambda: opens(NORMAL), "the finder put away hadn't left Normal")


def rows_copied(desk: Desk, pictures: Path) -> None:
    """Select the finder's first three rows, copy them as they read, and select them again."""
    held, opens, shows = desk.held, desk.opens, desk.shows
    press("Vjj")
    held(lambda: opens(LINES) and shows(THREE), "V, j and j hadn't selected three rows")
    shot(pictures, "7a-escape-capital-v-j-j")
    press("y")
    held(
        lambda: clipboard().splitlines() == ROWS, f"the rows as they read, {ROWS!r}, weren't yanked"
    )
    held(lambda: opens(NORMAL) and shows(TOOK), "y hadn't ended the selection and said how many")
    shot(pictures, "7b-y")
    press("gv")
    held(
        lambda: opens(LINES) and shows(THREE) and not shows(TOOK),
        "g and v hadn't selected again the three rows y copied",
    )
    shot(pictures, "7c-g-v")
    press("-k", "Escape")
    held(lambda: opens(NORMAL), "Escape hadn't ended the selection g and v made")


def to_the_receptors(desk: Desk, pictures: Path) -> None:
    """Come out of a quest's cells to what the finder lists and go in to the receptors."""
    held, shows = desk.held, desk.shows
    press(*MINUS)
    press(*MINUS)
    press("j")
    held(lambda: shows(RECEPTORS), "- twice and j hadn't gone on to the list of receptors")
    press("-k", "Return")
    held(lambda: shows(BROUGHT), "Return hadn't gone in to the receptors")
    shot(pictures, "15-minus-minus-j-return")
    press("-k", "Return")
    held(lambda: shows(NOTHING), "Return on a receptor hadn't said it has nothing to open")
    shot(pictures, "16-return")


def to_what_he_said(desk: Desk, pictures: Path) -> None:
    """Come out of the receptors and go in to what he said, the newest first and said whole."""
    held, shows = desk.held, desk.shows
    press(*MINUS)
    press("j")
    held(lambda: shows(SAID), "- and j hadn't gone on to the list of what he said")
    press("-k", "Return")
    held(lambda: shows(SPOKEN), "Return hadn't gone in to what he said, the newest said whole")
    shot(pictures, "17-minus-j-return")


def across_what_cells_say(desk: Desk, pictures: Path) -> None:
    """Come out of what he said, go in to the search and look a word up across the cells."""
    held, shows = desk.held, desk.shows
    press(*MINUS)
    press("jj")
    held(lambda: shows(SEARCH), "- and j twice hadn't gone on to the search across the cells")
    press("-k", "Return")
    held(
        lambda: shows(ASKS) and shows(SAYS_IT) and shows(LATELY) and shows(HEARD),
        "Return hadn't gone in to what every cell says, did and was told, under each cell",
    )
    held(lambda: shows(MURMURED), "what a cell murmured last wasn't a row under that cell")
    held(
        lambda: shows(LATER) and not shows(EARLIER),
        "of the two things a cell murmured the later wasn't the one row, nothing typed",
    )
    held(
        lambda: shows(LISTED) and not shows(OLDER),
        "an older thing a cell did wasn't held back, and counted, until a word is typed",
    )
    shot(pictures, "17a-minus-j-j-return")
    press(f"/{SPOKEN}")
    held(
        lambda: shows(PAIR) and not shows(WHOLE),
        "a word past where a row is cut hadn't kept that row and its cell, the row still cut",
    )
    press("-k", "Escape")
    press("j")
    held(lambda: shows(WHOLE), "a row cut at the list's width wasn't said whole beside it")
    shot(pictures, "17b-slash-escape-j")
    press(f"/{AGAIN}")
    held(
        lambda: shows(SAYS_IT) and shows(HEARD) and shows(SIX) and not shows(LATELY),
        "a word typed hadn't kept the two cells that say it or were told it, each with those rows",
    )
    held(lambda: shows(MURMURED), "a word a cell murmured hadn't kept that row under its cell")
    shot(pictures, "17c-slash-a-word")
    press("-k", "Escape")
    press(f"/{WROTE}")
    held(
        lambda: shows(TYPED) and shows(WRITTEN) and shows(TRIO),
        "a word only a cell's log holds hadn't found what he typed and its model wrote, under it",
    )
    shot(pictures, "17c1-slash-a-word-it-wrote")
    press("-k", "Escape")


def across_what_a_far_cell_wrote(desk: Desk, pictures: Path) -> None:
    """Look a word up that only a cell with no log on this machine wrote, asked of the node."""
    held, shows = desk.held, desk.shows
    press(f"/{FAR_WORD}")
    held(
        lambda: shows(FAR_WRITTEN) and shows(FAR_TYPED),
        "a word a cell with no log here wrote hadn't found its lines, asked of the node",
    )
    held(
        lambda: shows(FAR_OLDER) and shows(FAR_ROWS),
        "the older lines the node counted weren't one row, the oldest line among them",
    )
    held(
        lambda: shows(FAR_LEFT),
        "the cells the node said unread weren't counted, not searched, beside what he typed",
    )
    shot(pictures, "17c2-slash-a-word-a-far-cell-wrote")
    press("-k", "Escape")


def a_cell_closed(desk: Desk, pictures: Path) -> None:
    """Out in the list of every cell, ask to close one, keep it, close it, and bring it back."""
    held, shows = desk.held, desk.shows
    press(*MINUS)
    press("gg")
    press("-k", "Return")
    press(f"/{CLOSED}")
    held(lambda: shows(ITS_ROW), "the cell to close wasn't listed under a word of its name")
    press("-k", "Escape")
    press("dd")
    held(lambda: shows(CLOSE), "d twice hadn't asked whether to close the chosen cell")
    shot(pictures, "17d-slash-a-name-escape-d-d")
    press("-k", "Escape")
    held(lambda: not shows(CLOSE) and shows(ITS_ROW), "Escape hadn't kept the cell, asking no more")
    press("dd")
    held(lambda: shows(CLOSE), "d twice hadn't asked again once Escape had kept the cell")
    press("-k", "Return")
    held(lambda: shows(CLOSING), "Return hadn't said the cell asked about is closing")
    shot(pictures, "17e-escape-d-d-return")
    held(lambda: not shows(ITS_ROW), "the cell closed was still listed once the node said it ended")
    held(lambda: shows(HAS_CLOSED), "the line hadn't said the cell closed once its row had gone")
    shot(pictures, "17f-no-key-pressed")
    press("u")
    held(
        lambda: shows(BRINGING) and shows(RETURNS) and not shows(ITS_ROW),
        "u hadn't said the cell closed is being brought back, its row to return once it runs",
    )
    shot(pictures, "17g-u")
    held(lambda: shows(ITS_ROW), "the cell brought back wasn't listed once the node said it runs")
    held(lambda: shows(IS_BACK), "the line hadn't said the cell is back once its row had returned")
    shot(pictures, "17h-no-key-pressed")


def two_closes_taken_back(desk: Desk, pictures: Path) -> None:
    """Close that cell again and then another, and bring both back at one count."""
    held, shows = desk.held, desk.shows
    press("dd")
    held(lambda: shows(CLOSE), "d twice hadn't asked whether to close the cell brought back")
    press("-k", "Return")
    held(
        lambda: shows(HAS_CLOSED) and not shows(ITS_ROW),
        "the cell brought back hadn't closed a second time",
    )
    press(f"/{ALSO_CLOSED}")
    held(lambda: shows(ALSO_ROW), "a second cell to close wasn't listed under a word of its name")
    press("-k", "Escape")
    press("dd")
    press("-k", "Return")
    held(
        lambda: shows(ALSO_HAS_CLOSED) and not shows(ALSO_ROW),
        "the second cell hadn't closed, by a close of its own",
    )
    press("2u")
    held(
        lambda: shows(BRINGING_BOTH) and shows(BOTH_RETURN),
        "2 and u hadn't said the cells of both closes are being brought back",
    )
    shot(pictures, "17h1-two-closes-2-u")
    held(lambda: shows(ALSO_ROW), "the second cell wasn't listed once the node said it runs")
    held(lambda: shows(BOTH_BACK), "the line hadn't said both cells are back once they ran")
    shot(pictures, "17h2-no-key-pressed")


def a_close_asked_again(desk: Desk, pictures: Path) -> None:
    """Have a dot ask again as the last close asked, on the cell it took, and keep that cell."""
    held, shows = desk.held, desk.shows
    press(".")
    held(lambda: shows(ALSO_CLOSE), "a dot hadn't asked whether to close, as the last close asked")
    shot(pictures, "17h3-dot")
    press("-k", "Escape")
    held(
        lambda: not shows(ALSO_CLOSE) and shows(ALSO_ROW),
        "Escape hadn't kept the cell a dot asked about, asking no more",
    )


def a_buffer_left_behind(desk: Desk, pictures: Path) -> None:
    """Close the cell of the buffer shown before, and hold that buffer to saying what it was."""
    held, shows = desk.held, desk.shows
    press(":Ex")
    press("-k", "Return")
    held(lambda: shows(FINDER), ":Ex hadn't listed every cell")
    press(f"/{ALSO_CLOSED}")
    held(lambda: shows(ALSO_ROW), "the buffer's cell wasn't listed under a word of its name")
    press("-k", "Escape")
    press("dd")
    held(lambda: shows(ALSO_CLOSE), "d twice hadn't asked whether to close the buffer's cell")
    press("-k", "Return")
    held(
        lambda: shows(ALSO_HAS_CLOSED) and not shows(ALSO_ROW),
        "the buffer's cell hadn't closed",
    )
    press(":q")
    press("-k", "Return")
    held(
        lambda: not shows(FINDER) and desk.opens(NORMAL),
        ":q and Return hadn't put the list of every cell away",
    )
    press(":ls")
    press("-k", "Return")

    def said_what_it_was() -> bool:
        rows = screen(desk.listening).splitlines()
        return any(LEFT_BEHIND in row and ENDED_SO in row for row in rows)

    held(
        lambda: shows(BUFFERS) and said_what_it_was(),
        ":ls hadn't listed the buffer whose cell closed by what it was called, its session ended",
    )
    shot(pictures, "30b1-a-buffer-with-no-cell")
    press(":q")
    press("-k", "Return")
    held(lambda: not shows(BUFFERS), ":q and Return hadn't put the buffers away")
    press(ASKS_FOR_IT)
    press("-k", "Return")
    held(lambda: shows(NO_CELL), ":b and its number hadn't said the buffer has no cell, by name")
    held(lambda: shows(WAS_FOR), "a buffer with no cell hadn't said what its session was for")
    shot(pictures, "30b2-no-cell-by-name")
    held(lambda: desk.opens(NORMAL), "a buffer with no cell asked for hadn't left Normal")


def a_buffer_that_returns(desk: Desk, pictures: Path, before: str) -> None:
    """Open a cell, close it from the cell before, and hold its buffer to saying it returns."""
    held, shows = desk.held, desk.shows
    press(" ")
    press("f")
    held(lambda: shows(FINDER), "Space and f hadn't floated the finder")
    press(COMES_BACK)
    press("-k", "Return")
    title = before.replace(NAMED, ITS_TITLE)
    held(lambda: titles() == [title], f"no window was titled by the cell opened, {title!r}")
    press(*CTRL_6)
    held(lambda: titles() == [before], "Ctrl and 6 hadn't gone back from the cell opened")
    press("-k", "Escape")
    held(lambda: desk.opens(NORMAL), "Escape hadn't left the keys the window's")
    press(":Ex")
    press("-k", "Return")
    held(lambda: shows(FINDER), ":Ex hadn't listed every cell")
    press(f"/{CLOSED}")
    held(lambda: shows(ITS_ROW), "the cell opened wasn't listed under a word of its name")
    press("-k", "Escape")
    press("dd")
    held(lambda: shows(CLOSE), "d twice hadn't asked whether to close the cell opened")
    press("-k", "Return")
    held(lambda: shows(HAS_CLOSED) and not shows(ITS_ROW), "the cell opened hadn't closed")
    press(":q")
    press("-k", "Return")
    held(
        lambda: not shows(FINDER) and desk.opens(NORMAL),
        ":q and Return hadn't put the list of every cell away",
    )
    press(":ls")
    press("-k", "Return")

    def said_it_returns() -> bool:
        rows = screen(desk.listening).splitlines()
        return any(COMING in row and WAITS in row for row in rows)

    held(
        lambda: shows(BUFFERS) and said_it_returns(),
        ":ls hadn't said of the buffer whose cell closed that its session waits to start",
    )
    shot(pictures, "30b3-a-buffer-that-returns")
    press(":q")
    press("-k", "Return")
    held(lambda: not shows(BUFFERS), ":q and Return hadn't put the buffers away")
    press(ASKS_FOR_THAT)
    press("-k", "Return")
    held(
        lambda: shows(NOT_UP) and shows(WHY),
        ":b and its number hadn't said the buffer isn't up yet, with the node's why",
    )
    shot(pictures, "30b4-not-up-yet")
    held(lambda: desk.opens(NORMAL), "a buffer not up yet asked for hadn't left Normal")


def to_a_place_asked_for(desk: Desk, pictures: Path) -> None:
    """Ask to be asked where work begins, and name its place from those the node lists.

    The row under the line asks where. Letters no place holds have the line say so, the
    place named whole is listed over the one that only begins with what's typed, Tab writes
    that first one, and Return starts the work in it. Before any of it, the same places are
    listed over a `:Sprout` line that names one as it's typed, and Tab finishes it there,
    a folder of his home bare; that line is then left with nothing run.
    """
    held, shows = desk.held, desk.shows

    def listed() -> bool:
        # The longer name opens with the shorter, so the shorter read
        # first on the screen is a row of its own over the longer's.
        drawn = screen(desk.listening)
        return 0 <= drawn.find(PLACE) < drawn.find(BEGINS_WITH_IT)

    press(f"{SPROUTS_IN}{NAMES_A_PLACE}")
    held(
        listed,
        "a place typed on a :Sprout line hadn't listed the places that fit it over the line",
    )
    shot(pictures, "30b4-places-over-the-sprout-line")
    press("-k", "Tab")
    held(
        lambda: under(desk.listening) == f"{SPROUTS_IN}{PLACE}",
        "Tab hadn't written, on a :Sprout line, the place the prompt lists first",
    )
    shot(pictures, "30b5-a-place-on-the-sprout-line")
    press(*CTRL_U)
    # A folder of his home said first is a place to the line, so Tab
    # writes it bare: he typed no `++in=` and is shown none to remember.
    press(SPROUTS_AT_HOME)
    press("-k", "Tab")
    held(
        lambda: under(desk.listening) == AT_HOME,
        "Tab hadn't written a folder of his home bare on a :Sprout line",
    )
    shot(pictures, "30b6-a-home-folder-written-bare")
    press(*CTRL_U)
    press("-k", "BackSpace")
    held(lambda: desk.opens(NORMAL), "a :Sprout line emptied and erased hadn't given Normal")
    press(SPROUTS)
    press("-k", "Return")
    held(
        lambda: shows(ASKS_WHERE) and under(desk.listening) == PLACING.strip(),
        ":Sprout! of work that named no place hadn't asked him for one",
    )
    shot(pictures, "30c-asks-where")
    press(NO_SUCH_PLACE)
    held(lambda: shows(NO_PLACE), "letters no place holds hadn't had the line say none matches")
    press(*CTRL_U)
    held(
        lambda: shows(ASKS_WHERE) and not shows(NO_PLACE),
        "the line emptied hadn't asked him for a place again",
    )
    press(NAMES_A_PLACE)
    held(
        listed,
        "a zone's last step typed hadn't listed that zone over the one that begins with it",
    )
    shot(pictures, "30c1-places-listed")
    press("-k", "Tab")
    held(
        lambda: under(desk.listening) == f"{PLACING}{PLACE}",
        "Tab hadn't written the first place listed on the line",
    )
    press("-k", "Return")
    held(
        lambda: shows(SPROUTED_ON),
        "Return on the place hadn't had the line say the machine the work started on",
    )
    shot(pictures, "30c2-sprouted")


def seconds(desk: Desk, of: str) -> int | None:
    """Give the seconds the row under the line counts beside some words, none where it doesn't."""
    row = under(desk.listening)
    counted = re.search(r"\b(\d+) s\b", row) if of in row else None
    return int(counted.group(1)) if counted else None


def to_no_place(desk: Desk, pictures: Path, socket: Path, on: str) -> None:
    """Start work that names no place, and hold the line to what becomes of each.

    The node says on its socket that such work needs a repository, so the portal asks again with
    none, no key pressed. One work has no machine to run on, and the line says the node's
    why. The other no cloud machine takes, said by the node's code, so the portal asks
    once more for no cloud machine, no key pressed, and nothing else starts it here; it
    is on its way until the stand-in node is told it starts, and the row
    under the line says so, counted on; started, its cell isn't here, and that row says
    so, counted on, once the note that it started is put away. At its bound the line says
    once that none came, and the cell that comes after is said by its address and never
    opened: the window stays on the cell he asked from, titled `on`. The bound is longer
    than a step waits, so the count is first held to passing most of the way to it.
    """
    held, shows = desk.held, desk.shows
    press("-k", "Escape")
    held(lambda: desk.opens(NORMAL), "Escape hadn't left the keys the window's over the work")
    press(NO_MACHINE)
    press("-k", "Return")
    held(
        lambda: shows(NOT_SPROUTED) and shows(WHY_NOT),
        "work with no machine to run on hadn't had the line say the node's why",
    )
    shot(pictures, "30d1-no-machine-to-run-on")
    press(UNHOUSED)
    press("-k", "Return")
    held(
        lambda: seconds(desk, ON_ITS_WAY) is not None,
        "work no cloud machine takes hadn't been asked again with no repository and counted on",
    )
    glimpsed(desk, pictures, "30d2-sprouting-with-no-repository", ON_ITS_WAY)
    node_told(socket, STARTS)
    held(lambda: shows(SPROUTED_ON), "the line hadn't said the machine that work started on")
    # That note says the road the work was asked by, so it stands until
    # a line is typed under it: one opened and left puts it away.
    press(":")
    press("-k", "Escape")
    held(
        lambda: seconds(desk, NOT_HERE) is not None,
        "the row under the line hadn't said a cell started isn't here yet, counted on",
    )
    glimpsed(desk, pictures, "30d3-its-cell-isn-t-here-yet", NOT_HERE)
    held(
        lambda: (seconds(desk, NOT_HERE) or 0) >= COUNTS_PAST or shows(NONE_CAME),
        f"the row under the line hadn't counted a cell not here past {COUNTS_PAST} s",
    )
    held(
        lambda: shows(NONE_CAME) and shows(LISTED_ONCE),
        "the line hadn't said, at its bound, that no cell came and where one is found",
    )
    shot(pictures, "30d4-no-cell-after-its-bound")
    node_told(socket, COMES)
    held(
        lambda: shows(CAME_LATE) and shows(OPENS_LATE) and titles() == [on],
        "a cell that came after its bound wasn't said by its address, or was opened under him",
    )
    shot(pictures, "30d5-a-late-cell-said-not-opened")
    node_told(socket, GOES)


def back_in(desk: Desk, pictures: Path, socket: Path, left: str, before: str) -> None:
    """Hold a portal given no name, with no cell needing Joel, to the cell he was in last.

    And hold its Ctrl and 6 to the cell the window before showed last, titled `before`,
    its `:Sprout` to the cell of the work it starts, in the place he names, and work that
    names no place to what the line says of it.
    """
    desk.held(lambda: titles() == [left], f"no window was titled by the cell he left, {left!r}")
    desk.held(lambda: desk.shows(SOUGHT), "the cell he left hadn't drawn what it printed")
    desk.held(
        lambda: desk.opens(NORMAL),
        "the window hadn't opened in Normal over the cell he left",
    )
    if desk.shows(FINDER):
        sys.exit(f"a finder floated over the cell he left:\n{screen(desk.listening)}")
    niri("action", "maximize-column")
    desk.held(lambda: not desk.shows(LARGE), "the name of the cell he left was still over it")
    shot(pictures, "30-bare-again")
    press("-k", "Escape")
    desk.held(lambda: desk.opens(NORMAL), "Escape hadn't taken the keys from the cell")
    # Nothing is run in this window yet, so what Up gives is another's.
    press(":")
    press("-k", "Up")
    desk.held(
        lambda: under(desk.listening) == RAN_LAST,
        "Up on the command line hadn't given the line the window before ran last",
    )
    shot(pictures, "30-the-line-ran-last")
    press("-k", "Escape")
    desk.held(lambda: desk.opens(NORMAL), "Escape hadn't put the command line away")
    press(":ls")
    press("-k", "Return")
    desk.held(
        lambda: desk.shows(BUFFERS) and desk.shows(KEPT) and desk.shows(COME_TO),
        ":ls hadn't listed the buffer the window before showed as the one to go back to, "
        "then the cell this one opened on",
    )
    shot(pictures, "30a-buffers-kept")
    press(":q")
    press("-k", "Return")
    desk.held(lambda: not desk.shows(BUFFERS), ":q and Return hadn't put the buffers away")
    press(*CTRL_6)
    desk.held(
        lambda: titles() == [before],
        "Ctrl and 6 hadn't opened, in the next window, the cell the window before showed last",
    )
    shot(pictures, "30b-ctrl-6-in-the-next-window")
    press("-k", "Escape")
    desk.held(lambda: desk.opens(NORMAL), "Escape hadn't left the keys the window's")
    a_buffer_left_behind(desk, pictures)
    a_buffer_that_returns(desk, pictures, before)
    to_a_place_asked_for(desk, pictures)
    sprouted = before.replace(NAMED, SPROUTED)
    desk.held(
        lambda: titles() == [sprouted],
        "the window hadn't opened the cell of the work it started once the node held it",
    )
    shot(pictures, "30d-sprout-opens-its-cell")
    to_no_place(desk, pictures, socket, sprouted)
    to_a_look_s_cell(desk, pictures, before, sprouted)
    desk.closed()


def to_a_look_s_cell(desk: Desk, pictures: Path, before: str, led_to: str) -> None:
    """Go back a cell, and hold Return on a look nothing here opens to showing its session's cell.

    The look is at its session's own screen, so no opener is handed anything:
    it is read in the cell Return shows, and its session is told he saw it,
    so it has left the list once its cell is shown.
    """
    held, opens, shows = desk.held, desk.opens, desk.shows
    pages = Path(os.environ["HOME"]) / PAGES
    handed = pages.read_text()
    press("-k", "Escape")
    held(lambda: opens(NORMAL), "Escape hadn't left the keys the window's over the work's cell")
    press(*CTRL_6)
    held(lambda: titles() == [before], "Ctrl and 6 hadn't gone back from the cell of the work")
    press(":Looks")
    press("-k", "Return")
    held(lambda: shows(ITS_SCREEN), ":Looks hadn't listed the screen the work's session says")
    shot(pictures, "30e-a-look-at-a-screen")
    press("-k", "Return")
    held(
        lambda: titles() == [led_to],
        "Return on a look at its session's own screen hadn't shown that session's cell",
    )
    held(
        lambda: not shows(ITS_SCREEN) and opens(NORMAL),
        "the list of looks was still over the cell a look led to, or the keys weren't the window's",
    )
    held(lambda: pages.read_text() == handed, "a look nothing here opens was handed to the opener")
    shot(pictures, "30f-a-look-led-to-its-cell")
    press(":Looks")
    press("-k", "Return")
    held(
        lambda: shows(NO_LOOK) and not shows(ITS_SCREEN),
        "a look that led to its session's cell was listed still, its session not told he saw it",
    )
    held(lambda: pages.read_text() == handed, "a look that led to a cell was handed on afterwards")
    press(":q")
    press("-k", "Return")
    held(lambda: not shows(NO_LOOK) and opens(NORMAL), ":q and Return hadn't put the looks away")


def started_again(desk: Desk, pictures: Path, said: list[str], title: str) -> None:
    """Type `:restart` and Return, and hold the same kitty to the same cell under a new portal.

    The portal installed takes the place of the one running, in the terminal that one
    gave back. Kitty's screen can't tell one program from the next where both draw the
    same cell, so the journal tells them apart: the window he ended says it was started
    again, and an opening is said after it, on the cell the one before it opened on.
    """
    held = desk.held

    def opened() -> list[str]:
        return [entry.splitlines()[0] for entry in said if entry.startswith(OPENED_ON)]

    def again() -> bool:
        ends = [nth for nth, entry in enumerate(said) if STARTED_AGAIN in entry]
        return bool(ends) and any(entry.startswith(OPENED_ON) for entry in said[ends[-1] + 1 :])

    before = opened()
    press(RESTARTS)
    held(lambda: under(desk.listening) == RESTARTS, "the line didn't hold :restart as typed")
    press("-k", "Return")
    held(
        again,
        ":restart and Return hadn't told the journal he started the portal again, then of a "
        f"window opened after it: {said!r}",
    )
    held(
        lambda: opened()[-1] == before[-1] and len(opened()) == len(before) + 1,
        f"the portal started again hadn't opened once, on the cell the one before it did: {said!r}",
    )
    held(lambda: titles() == [title], f"the window started again wasn't titled {title!r}")
    held(lambda: desk.opens(NORMAL), "the portal started again hadn't opened in Normal")
    if desk.shows(FINDER):
        sys.exit(f"a finder floated over the cell started again on:\n{screen(desk.listening)}")
    shot(pictures, "31a-started-again")


def asked_for_at_once(desk: Desk, pictures: Path, said: list[str], left: str) -> None:
    """Hold a portal just opened to saying a kept buffer of no cell isn't up yet, asked first.

    The cell he was in last is the one `:Sprout` opened in the window before,
    the work that window started: he asked for it by starting it, so this one
    opens on it with no finder to choose by, the keys the window's. The
    buffers aren't listed before one is asked for, so what the line says of
    it is what the window asked the node as it opened and not what `:ls` asks.
    """
    held, shows = desk.held, desk.shows
    held(lambda: titles() == [left], f"no window was titled by the cell he sprouted, {left!r}")
    held(lambda: desk.opens(NORMAL), "the window hadn't opened in Normal on the cell he sprouted")
    if shows(FINDER):
        sys.exit(f"a finder floated over the cell he sprouted:\n{screen(desk.listening)}")
    press(ASKS_FOR_THAT)
    press("-k", "Return")
    held(
        lambda: shows(NOT_UP) and shows(WHY),
        "a window just opened hadn't said, at his first key, that a buffer it kept isn't up yet",
    )
    shot(pictures, "31-not-up-yet-at-his-first-key")
    started_again(desk, pictures, said, left)
    desk.closed()


def through_a_record(desk: Desk, pictures: Path, title: str) -> None:
    """Read the record of the session of a cell asked for by name, by his keys, and leave it."""
    held, opens, shows = desk.held, desk.opens, desk.shows
    held(lambda: titles() == [title], f"no window was titled by the cell asked for, {title!r}")
    held(lambda: shows(SOUGHT), "the cell asked for hadn't drawn what it printed")
    # At the screen's whole width, which is the width he reads at.
    niri("action", "maximize-column")
    # Whoever has the keys over a cell he named, Escape leaves them the window's.
    press("-k", "Escape")
    held(lambda: opens(NORMAL), "Escape hadn't taken the keys from the cell asked for")
    press(RECORDS)
    press("-k", "Return")
    held(
        lambda: shows(ASKED_IT) and all(shows(wrote) for wrote in ANSWERED),
        ":Record hadn't shown what he typed to the session and the two lines its model wrote",
    )
    held(
        lambda: not (shows(SOUGHT) or shows(THOUGHT) or shows(PRINTED)),
        "a record was shown with what its cell printed, a tool printed or the model thought",
    )
    held(
        lambda: all(shows(row) for row in OTHER_ROWS),
        f"the record hadn't a row of each other kind, which read {OTHER_ROWS!r}",
    )
    held(
        lambda: not (shows(REPORTING) or shows("Mesh message")),
        "a record's row still began by the harness's own sentence over a job or a message",
    )
    held(
        lambda: under(desk.listening) == RECORD_SAYS,
        "the row under the line hadn't said whose record is read and how to go back, alone",
    )
    held(lambda: opens(NORMAL), "a record shown hadn't left the keys the window's, in Normal")
    held(lambda: not shows(ASKED_FOR), "the name of the cell asked for was still over its record")
    shot(pictures, "32-record")
    press("ggjjV")
    held(lambda: opens(LINES), "g twice, j twice and V hadn't selected a line of the record")
    press("y")
    held(
        lambda: copied() == [ASKED_IT],
        f"the record's third line, {ASKED_IT!r}, wasn't on the clipboard",
    )
    press(f"/{ONE_HOLDS}")
    press("-k", "Return")
    held(lambda: opens(NORMAL), "Return hadn't ended the search of the record")
    press("V")
    held(lambda: opens(LINES), "a search and V hadn't selected a line of the record")
    press("y")
    held(
        lambda: copied() == [ANSWERED[1]],
        f"the line searched for, {ANSWERED[1]!r}, wasn't on the clipboard",
    )
    shot(pictures, "33-a-search-in-a-record")
    by_what_he_typed(desk, pictures)
    press(":q")
    press("-k", "Return")
    held(
        lambda: shows(SOUGHT) and not shows(ASKED_IT) and titles() == [title],
        ":q and Return over a record hadn't shown its cell again in the window still open",
    )
    # Its name would stand a second and a half, so it is looked for once, as the cell shows.
    if shows(ASKED_FOR):
        read = screen(desk.listening)
        sys.exit(f"the cell's name was said over it as its own record was left:\n{read}")
    held(
        lambda: UNTYPED in placed(desk.listening),
        "a key pressed over the record had reached the cell under it",
    )
    held(lambda: opens(NORMAL), "a record left hadn't left the keys the window's, in Normal")
    shot(pictures, "34-back-from-a-record")
    desk.closed()


def by_what_he_typed(desk: Desk, pictures: Path) -> None:
    """Go through a record by the things he typed, by the keys and by the list of its parts."""
    held, opens, shows = desk.held, desk.opens, desk.shows
    # From the record's top the key goes on to the next thing he typed, past
    # all that came of the first: to the row of when, two over his words.
    press("gg]]jjV")
    held(lambda: opens(LINES), "] twice, j twice and V hadn't selected a line of the record")
    press("y")
    held(
        lambda: copied() == [ASKED_NEXT],
        f"two rows under where ] twice went wasn't what he typed next, {ASKED_NEXT!r}",
    )
    press("gO")
    held(
        lambda: shows(TWO) and shows(f"  {ASKED_IT}") and shows(f"  {ASKED_NEXT}"),
        "g and O over a record hadn't listed the two things he typed, each after its when",
    )
    shot(pictures, "33a-g-capital-o-in-a-record")
    # The choice is on the one he stands in, the second: the first is over it.
    press("k")
    press("-k", "Return")
    held(lambda: not shows(TWO), "Return on a part of a record hadn't put its list away")
    held(lambda: opens(NORMAL), "a record's list put away hadn't left Normal")
    press("jjV")
    held(lambda: opens(LINES), "j twice and V hadn't selected a line of the record")
    press("y")
    held(
        lambda: copied() == [ASKED_IT],
        f"Return on the first thing he typed hadn't gone to the row over {ASKED_IT!r}",
    )


def a_picture_pasted_afar(desk: Desk, pictures: Path, said: list[str], title: str) -> None:
    """Paste a picture over the cell on another machine, and hold its file there to each byte."""
    held, opens = desk.held, desk.opens
    held(lambda: titles() == [title], f"no window was titled by the far cell, {title!r}")
    held(lambda: desk.shows(SOUGHT), "the far cell hadn't drawn what it printed")
    # At the screen's whole width, so the path typed is on one row.
    niri("action", "maximize-column")
    # Whoever has the keys over a cell he named, Escape leaves them the window's.
    press("-k", "Escape")
    held(lambda: opens(NORMAL), "Escape hadn't taken the keys from the far cell")
    copied = Path(os.environ["HOME"]) / "picture.png"
    copied.write_bytes(PICTURE)
    # wl-copy stays to hand the picture on, so nothing it says is waited for.
    with copied.open("rb") as picture:
        subprocess.run(
            ["wl-copy", "--type", "image/png"],
            stdin=picture,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
            check=True,
            timeout=DEADLINE,
        )
    press("i")
    held(lambda: opens(CELL), "i hadn't given the far cell the keys")
    press(*CTRL_V)
    typed: list[str] = []

    def arrived() -> bool:
        # A row the cell's terminal broke the path over is read as one.
        typed[:] = PASTED.findall(screen(desk.listening).replace("\n", ""))
        return bool(typed)

    held(arrived, "Ctrl+V over a far cell hadn't typed a picture's path at the cell's prompt")
    file = Path(typed[0])
    if file.read_bytes() != PICTURE:
        sys.exit(f"{file} held {file.stat().st_size} bytes that aren't the picture copied")
    beside = sorted(entry.name for entry in file.parent.iterdir())
    if beside != [file.name] or file.stat().st_mode & 0o777 != OWN:
        rights = oct(file.stat().st_mode & 0o777)
        sys.exit(f"{file} was left with rights {rights} among {beside}, not alone and his own")
    held(
        lambda: any(SENDING in entry for entry in said),
        "the journal wasn't told a picture was being sent, or to which machine",
    )
    held(lambda: opens(CELL), "a picture pasted had taken the keys from the far cell")
    shot(pictures, "35-a-picture-pasted-afar")
    desk.closed()


def ended(program: subprocess.Popen[bytes]) -> None:
    """End a program, killing it where it hasn't gone by itself in time."""
    program.terminate()
    try:
        program.wait(timeout=PATIENCE)
    except subprocess.TimeoutExpired:
        program.kill()
        program.wait()


def windowed(
    serving: subprocess.Popen[bytes], socket: Path, typed: Callable[[Desk], None], *more: str
) -> None:
    """Run the portal in a kitty of its own, and hold both to ending well.

    `more` is what the portal is run with besides its realm and `--hold`: it names no
    cell but where `more` names one.
    """
    listening = f"unix:{socket.with_name('kitty.sock')}"
    ending = socket.with_name("portal-ended")
    ending.unlink(missing_ok=True)
    # Only the account's kitty.conf lets this socket be asked anything, so
    # a kitty that hadn't read it fails the first step to read its screen.
    kitty = subprocess.Popen(
        [
            *("kitty", "--listen-on", listening),
            *(*ENDING, str(ending)),
            *("portal", "--realm", REALM, "--hold", *more),
        ],
    )
    try:
        typed(Desk(serving, kitty, listening))
        # No window is left whether the portal left at `:q`, died at it
        # or kitty fell over, and only the first ends both well.
        try:
            left = kitty.wait(timeout=DEADLINE)
        except subprocess.TimeoutExpired:
            sys.exit(f"{DEADLINE} s after its window closed, kitty hadn't ended")
        if left != 0:
            sys.exit(f"kitty ended with {left} once its window closed")
        went = ending.read_text().strip() if ending.exists() else "nothing said of how"
        if went != "0":
            sys.exit(f"the portal ended with {went} once :q was typed")
    finally:
        ended(kitty)


def journal(path: Path) -> list[str]:
    """Stand in for the login's journal at `path`, and give each entry sent there as it comes."""
    heard = sockets.socket(sockets.AF_UNIX, sockets.SOCK_DGRAM)
    heard.bind(str(path))
    entries: list[str] = []

    def hears() -> None:
        # Read as they come, so the portal, which waits on no journal,
        # never finds this one full and leaves an entry unsaid.
        while True:
            entries.append(heard.recv(65536).decode())

    threading.Thread(target=hears, daemon=True).start()
    return entries


def journalled(entries: list[str]) -> None:
    """Hold the portal to what it says of a window it closed: its opening, a note, its end."""
    closed = "\nPORTAL_ENDED=he closed it\n"
    until(
        lambda: any(closed in entry for entry in entries), lambda: f"the journal held {entries!r}"
    )
    said = list(entries)
    named = all("\nSYSLOG_IDENTIFIER=portal\n" in entry for entry in said)
    opened = said[0].startswith("MESSAGE=opened on ")
    noted = any("\nPORTAL_SAID=" in entry for entry in said)
    if not (named and opened and noted and closed in said[-1]):
        sys.exit(f"the journal wasn't told of an opening, a note and then its end: {said!r}")
    entries.clear()


def logged(home: Path) -> None:
    """Write the log pi would keep of one cell's session, where pi keeps them under `home`."""
    calls = [
        {"type": "thinking", "thinking": THOUGHT},
        {"type": "toolCall", "id": "c1", "name": "bash", "arguments": {"command": RAN}},
        {"type": "toolCall", "id": "c2", "name": "read", "arguments": {"path": "List.qml"}},
    ]
    printed = {"toolName": "bash", "toolCallId": "c1", "isError": False}
    refused = {"toolName": "read", "toolCallId": "c2", "isError": True}
    wrote = [{"type": "text", "text": "\n\n".join(ANSWERED)}]
    # An entry that names its own type is no message, and is kept as it is.
    said: list[dict[str, object]] = [
        {"role": "user", "content": ASKED_IT, "timestamp": TYPED_AT},
        {"role": "assistant", "content": calls},
        {"role": "toolResult", "content": [{"type": "text", "text": PRINTED}]} | printed,
        {"role": "toolResult", "content": [{"type": "text", "text": NO_FILE}]} | refused,
        {"type": "custom_message", "customType": "mesh", "display": True, "content": PEER},
        {"role": "user", "content": PASSED},
        {"role": "user", "content": FAILED},
        {"type": "compaction", "tokensBefore": SUMMED_FROM, "summary": "He asked of the drawer."},
        {"role": "assistant", "content": wrote},
        {"role": "user", "content": ASKED_NEXT, "timestamp": TYPED_AT + 240_000},
        {"role": "assistant", "content": [{"type": "text", "text": ANSWERED_NEXT}]},
    ]
    entries: list[dict[str, object]] = [
        {"type": "session", "version": 3, "id": "id-DRAWER", "cwd": "/home/joel/src/core.nix"}
    ]
    for nth, one in enumerate(said):
        kept = one if "type" in one else {"type": "message", "message": one}
        entries.append({"id": f"e{nth}", **kept})
    log = home / ".pi" / "agent" / "sessions" / LOG
    log.parent.mkdir(parents=True)
    # With nothing between a name and what it holds, as pi writes a line: the
    # portal looks for who wrote one before it reads it.
    lines = [json.dumps(entry, separators=(",", ":")) for entry in entries]
    log.write_text("".join(f"{line}\n" for line in lines))


def main() -> None:
    """Start the stand-in node, type into the portal's kitty five times over, and end all."""
    node, pictures, mark, command = sys.argv[1], Path(sys.argv[2]), sys.argv[3], sys.argv[4:]
    socket = Path(os.environ["XDG_RUNTIME_DIR"]) / "mycelium" / f"{REALM}.sock"
    socket.parent.mkdir()
    seen = Path(os.environ["XDG_STATE_HOME"]) / "portal" / "seen" / REALM
    seen.parent.mkdir(parents=True)
    seen.write_text(SEEN)
    logged(Path(os.environ["HOME"]))
    # Where the stand-in for the desktop's shell says what it brought back.
    os.environ["SHELL_STANDING_IN_TELLS"] = str(socket)
    # Where the portal says what it showed him, in place of the journal.
    os.environ["PORTAL_JOURNAL"] = str(socket.with_name("journal"))
    output = next(iter(json.loads(niri("--json", "outputs"))))
    niri("output", output, "scale", SCALE)
    serving = subprocess.Popen([sys.executable, node, str(socket), *command])
    try:
        until(socket.exists, lambda: "the stand-in node hadn't opened its socket", node=serving)
        named, left = f"{mark} {NAMED}", f"{mark} {LEFT}"
        said = journal(socket.with_name("journal"))

        def after_a_boot(desk: Desk) -> None:
            waited_for(desk, pictures, socket, named)
            typed_into(desk, pictures, socket, (named, left))

        # The first window is opened as the launcher's row opens one, into
        # a node that has begun no session yet.
        node_told(socket, BOOTED)
        windowed(serving, socket, after_a_boot, "--wait")
        journalled(said)
        # Joel answered the cell that needed him, as the stand-in reads it,
        # so the next portal has no cell to open but the one he was in.
        socket.with_suffix(".answered").touch()
        windowed(serving, socket, lambda desk: back_in(desk, pictures, socket, left, named))
        # The third opens on the work the second started, with the buffers
        # that one kept: two of them have no cell, and one of those returns.
        sprouted = f"{mark} {SPROUTED}"
        windowed(serving, socket, lambda desk: asked_for_at_once(desk, pictures, said, sprouted))
        # The fourth is asked for a cell by its address, the one whose
        # session's log is written here, and reads that session's record.
        own = f"{mark} {ITS_OWN}"
        windowed(serving, socket, lambda desk: through_a_record(desk, pictures, own), RECORDED)
        # The fifth is asked for the cell that runs on another machine, and
        # pastes a picture there.
        far = f"{mark} {ITS_FAR}"
        windowed(
            serving, socket, lambda desk: a_picture_pasted_afar(desk, pictures, said, far), AFAR
        )
    finally:
        ended(serving)


if __name__ == "__main__":
    main()
