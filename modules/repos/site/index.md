# Code

Every repository on the machine as one outline, by what is growing in it:
which of its trees are being written, which of its changes wait and on
what, and the cells at work in each. The page watches the repos daemon's
records live over the sites' server, and redraws the moment git writes a
branch, a tree is cut or a change's checks move. Nothing on it changes
anything: what's done to a repository is done from its row in the
launcher's Code, which its way out "the launcher" opens, the row
selected. There it's pulled, its gone trees forgotten, keeping locked
ones and every branch, and none while a gone tree holds commits no branch
has; and its store gathered when git would gather it, each act offered
only where it has something to do.

## How to Read It

- **One row for each repository that is active:** one a tree of which was
  written today or this week, a change of which asks something or has
  checks running, or a cell works in. Each keeps its place by name. The
  row is its tree, its name, one phrase and when it was last written.
  The tree's crown grows with the trees cut from it; its leaves are
  those trees, filled when written today and outlined this week; buds on
  its rim are its changes; threads under it are the cells at work there.
- **The one phrase** says what asks first: cells waiting on Joel, changes
  whose checks fail, changes sent back for more work. Where nothing asks
  it says what happened, and where nothing did, how big the repository
  is. "upkeep due" follows when git would gather its store now.
- **The ones at rest are one row,** which says how many they are and when
  the last was written. Opened, they are rows at the same level, a size
  smaller, each saying its size and what its stores weigh.
- **A row opens in place, under itself.** A repository opens to its
  changes, with how their checks and reviews stand; its checkouts, where
  it has several or a cell works in one; and its trees, those written
  today and this week listed, twelve at most with the ones cells work in
  or a change names first, the rest behind a fold, and the resting and
  the gone each behind a fold that opens at the same level. A tree opens
  to the cells at work in it, a cell to how it stands, and a change to
  what fails.
- **Under what is open, one quiet line of facts:** a repository's
  checkout, what works in it and which repositories its cells join it to,
  each linked to its row here; a tree's folder, its change and what works
  in it; a cell's standing, its folder and where else it works.
- **On the one open deepest, the ways out of it,** as words wearing a key
  each: the launcher, where its remote keeps it, a cell's own window, a
  cell on the map.
- **One thing is open at a time at each level,** and everything that isn't
  on the way to it steps back: its words go quiet and its drawing faint.
  The address follows what is open, so a link or a reload opens it again.
- **Where the reader is:** the row's name in the page's colour and a sprig
  in the margin, whichever of the keys or the pointer put it there.
- **At the foot, one small line:** whether what it shows is live, since
  when it isn't, and what the daemon couldn't read.

What works in a repository is read once a minute from Linux's `/proc`:
each of Joel's processes whose working folder lies in a checkout or tree
counts for the deepest one holding it, its memory its proportional share,
so libraries several share count once between them, and its processor
time with its children's once it has waited on them, so a build's
compilers count in the cargo that ran them, and a child already counted
isn't counted again. Time counts only through a process working in a
folder at both readings: one working out of every tree, or under `sudo`,
counts for none of that time, and one waited on by a process outside
every folder, as the user's service manager, loses its last minute. The
share is of the waking time between readings,
so a suspend leaves it as it was. A build the Nix daemon runs
for one works as its own user in its own folder, so it's counted
nowhere, and a Mac says none of it. Where the daemon can't say, the page
says nothing of it, and the rest of the page stands as it was; until its
reading of `/proc` first answers, and once its last reading is three
minutes old with none newer, each repository says its processes are
unread rather than that nothing works in it. That's judged as each
reading of the disk ends, at least once a minute, so it's said late by
a minute, or by one reading of a disk slower than that, at most. A
tree newer than the last reading says its own unread until the next
looks in it, and its repository says what was read of the rest, with
no share of a core until a second reading has looked in the tree.

## Keys

| Key       | Does                                                          |
| --------- | ------------------------------------------------------------- |
| j, k      | Step to the next or the last row, whatever it is              |
| g, G      | Go to the first or the last                                   |
| Return    | Open the row in place, or shut it; a fold opens to its rows   |
| -         | Step out: shut what is open deepest                           |
| /         | Find a repository by its name; Return goes to the first found |
| Esc       | Step out, then let go of what was found                       |
| o         | Take it up in the launcher                                    |
| r         | Open it where its remote keeps it                             |
| w         | Go to a cell's own window                                     |
| m         | Open a cell on the map                                        |
| y         | Copy the folder of the row the cursor is on                   |
| ?, F1     | The list of keys                                              |

The arrows step and open as j, k, Return and - do, and Home and End go to
the first and the last row.

## What the Data Holds

The repos daemon (`repos serve`) holds six kinds of record. The sole
`reading` has `machine`, `roots` and `sources`, each source with its
`name`, `what` and `unread` list. Each `repository:<key>` has `name`,
`owner`, `remotes`, `trunk`, `written_at` and `read_through`. Each
`checkout:<path>` has `repository`, `path`, `bare`, `head`,
`written_at`, `weight`, `branches` and `config_bytes`, the last two its
local branch count and its config's bytes, null where they couldn't be
read. Each `tree:<path>` has `repository`, `checkout`, `path`,
`snapshot`, `present`, `head`, `written_at` and `change`. Each
`change:<key>#<number>`, or `@<branch>` before GitHub numbers it, has its
`title`, `branch`, `checks` and `review`. Each `using:<key>` has its
`repository`, its `processes`, `memory` in bytes and `cpu` as a share of
one core, null until two readings are a minute apart and after a reading
held up, all three null while the reading has stopped answering or
looked in none of its folders, and `folders`, each checkout or tree
anything works in with its `path` and the same three, null for a tree
newer than the reading.
Times are RFC 3339, UTC.

`repos --json` says the same as one record, and `repos <name>` one
repository.

The cells at work come from the machine's mycelium node, its `cell` kind:
each cell's `name`, `cwd`, `title`, `standing` and `networks`. A cell is
at work in the deepest tree or checkout its `cwd` lies in.
