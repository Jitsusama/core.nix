# Tab After Omni's Session Go Offers the Portal's Cells

Core's branch `jitsusama/omni-tab-asks-the-portal` at `dd5dc52dafd5`
(pull request 8771): typing `omni mycelium session go` and Tab in
zsh offers every session's cell by its address, with its name beside
it, the one that needs Joel first. Omni asks the portal, which asks
the node.

## In Kitty on Niri

The pictures are the account's kitty on niri nested in a build's
sandbox, at his laptop's scale, from core's check
`portal-takes-keys-in-kitty-on-niri` run once by hand with kitty
starting zsh in place of the portal. That zsh read only a prompt,
the `_omni` the branch's build writes and `compinit`, with the
branch's omni and portal on its path; the node was the check's
stand-in, at the socket of a realm the environment named, so the
line names no node. Each step waited on what kitty said its screen
held before the next key.

| Picture | Typed | What the run held to before it |
| --- | --- | --- |
| `1-typed.png` | `omni mycelium session go` and a space | the line holds the words |
| `2-tab.png` | Tab | the eight cells are listed, `MIRROR`, which needs him, first |
| `3-tab-again.png` | Tab | the line reads `omni mycelium session go MIRROR` |
| `4-return.png` | Return | the window is titled by that cell, and the cell has drawn |
| `5-shift-escape.png` | Shift+Escape | the portal's line opens with Normal |
| `6-colon-q.png` | `:q`, Return | zsh's prompt is back |

`exit` and Return then closed the window.

## What zsh Showed

A zsh 5.9 line editor driven through a pseudo-terminal, with the
same script and the omni and portal built from that commit, against
the same stand-in node at the realm's socket. Each block is what was
typed, a Tab written `<Tab>`, and the screen after it with its
escape codes taken out:

```text
% omni mycelium session go <Tab>
MIRROR  -- The Mirror Builds Every Hour
DRAWER  -- A Drawer Draws in Time While Joel Types
KEYS02  -- Keys for Rooms, Cut by the Node
GATE01  -- Gate on a Room, Run in the Sandbox It Builds
ROOMS1  -- Rooms Link to Rooms
LAUNCH  -- The Launcher Finds a Cell by Its Name
STEWRD  -- The Steward Keeps What Waits on Joel
OLDONE  -- An Old Room Nobody Has Opened Since Spring

% omni mycelium session go M<Tab>
% omni mycelium session go MIRROR 

% omni my ses g K<Tab>
% omni my ses g KEYS02 

% omni cell go --realm home <Tab>
MIRROR  -- The Mirror Builds Every Hour
DRAWER  -- A Drawer Draws in Time While Joel Types
KEYS02  -- Keys for Rooms, Cut by the Node
GATE01  -- Gate on a Room, Run in the Sandbox It Builds
ROOMS1  -- Rooms Link to Rooms
LAUNCH  -- The Launcher Finds a Cell by Its Name
STEWRD  -- The Steward Keeps What Waits on Joel
OLDONE  -- An Old Room Nobody Has Opened Since Spring

% omni mycelium session go -<Tab><Tab>
% omni mycelium session go --
--hold     -- keep an end you didn't ask for on the screen until Return
--realm    -- the realm whose node is asked, or MYCELIUM_REALM's
--socket   -- the node's socket, if not where the realm's goes
--json     -- Print JSON instead of text
--format   -- Print as text, json or jsonl (default text)
--color    -- Colour the output: auto, always or never (default auto)
--verbose  -- Say more, as a failure's causes
--help     -- Show help
--version  -- Show the version

% omni mycelium session go MIRROR <Tab>
% omni mycelium session go MIRROR 

% omni mycelium session list <Tab>
% omni mycelium session list 

% omni mycelium session <Tab>
list  -- every session, or what one is
go    -- goes to a session here: one named, the first needing Joel, or the finder
new   -- starts a session on a link or words
talk  -- steers a session from standard input
move  -- carries a session to another machine
```

And with omni on the path and no portal:

```text
% omni mycelium session go <Tab>
% omni mycelium session go 
```

What is offered after `session go` is what `portal` and Tab offers,
in the finder's order: what needs him, what's stuck, then the rest.
Words cut short and an old word (`cell`) reach the same place. After
`session list` nothing is offered, since the table says only the
portal completes, and up to the action the words are omni's own, as
before. Where the portal isn't on the machine the line is left as it
was with nothing said.

## Not Shown

- Joel's own zsh on his desktop against the live node: the room
  can't run one, and his zsh's own settings (its menu, its matching
  of capitals) are not this zsh's.
- A kept check of zsh: the run in kitty was by hand and its change
  to the check was put back. Core's tests hold what omni becomes on
  Tab, and a kept check runs the built omni against the built portal
  for the portal's options, with no node.
- Tab after any other action, as `session list` or `machine show`:
  the table names no other program that completes yet.
- A node slower than the second the kit waits, where Tab offers
  nothing.
