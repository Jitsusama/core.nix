# Tab Offers the Portal's Cells

Core's branch `jitsusama/portal-completes-sessions` at `e1a3443c2aab`
(pull request 8757): typing `portal` and Tab in zsh offers every
session's cell by its address, with its name beside it, the one that
needs Joel first.

## In Kitty on Niri

The pictures are the account's kitty on niri nested in a build's
sandbox, at his laptop's scale, from core's check
`portal-takes-keys-in-kitty-on-niri` run once by hand with kitty
starting zsh in place of the portal. That zsh read only a prompt,
the `_portal` the branch's build writes and `compinit`; the node was
the check's stand-in, at the socket of a realm the environment
named, so the line names no node. Each step waited on what kitty
said its screen held before the next key.

| Picture | Typed | What the run held to before it |
| --- | --- | --- |
| `1-portal.png` | `portal` and a space | the line holds the word |
| `2-tab.png` | Tab | the eight cells are listed, `MIRROR`, which needs him, first |
| `3-tab-again.png` | Tab | the line reads `portal MIRROR` |
| `4-return.png` | Return | the window is titled by that cell, and the cell has drawn |
| `5-colon-q.png` | Shift+Escape, `:q`, Return | zsh's prompt is back |

Between the last two the run also typed the search, `V` and `y` of
the check as it stands, which went as in `in-kitty-1`; `exit` and
Return then closed the window.

## What zsh Showed

A zsh 5.9 line editor driven through a pseudo-terminal, with the
same script and the portal built from that commit, against the same
stand-in node. Each block is what was typed, a Tab written `<Tab>`,
and the screen after it with its escape codes taken out:

```text
% portal --socket /tmp/run/n.sock <Tab>
MIRROR  -- The Mirror Builds Every Hour
DRAWER  -- A Drawer Draws in Time While Joel Types
KEYS02  -- Keys for Rooms, Cut by the Node
GATE01  -- Gate on a Room, Run in the Sandbox It Builds
ROOMS1  -- Rooms Link to Rooms
LAUNCH  -- The Launcher Finds a Cell by Its Name
STEWRD  -- The Steward Keeps What Waits on Joel
OLDONE  -- An Old Room Nobody Has Opened Since Spring

% portal --socket /tmp/run/n.sock M<Tab>
% portal --socket /tmp/run/n.sock MIRROR 

% portal --socket /tmp/run/n.sock MIRROR <Tab>
% portal --socket /tmp/run/n.sock MIRROR 

% portal -v --socket /tmp/run/n.sock K<Tab>
% portal -v --socket /tmp/run/n.sock KEYS02 

% portal --socket /tmp/run/n.sock help <Tab>
% portal --socket /tmp/run/n.sock help 

% portal -<Tab><Tab>
% portal --
--hold     -- keep an end you didn't ask for on the screen until Return
--realm    -- the realm whose node is asked, or MYCELIUM_REALM's
--socket   -- the node's socket, if not where the realm's goes
--json     -- Print JSON instead of text
--format   -- Print as text, json or jsonl (default text)
--color    -- Colour the output: auto, always or never (default auto)
--verbose  -- Say more, as a failure's causes
--help     -- Show help
--version  -- Show the version

% portal --socket /tmp/run/none.sock <Tab>
% portal --socket /tmp/run/none.sock 
```

The list is in the finder's order: what needs him, what's stuck,
then the rest. After a word nothing is offered, `help` being a name
like any other to the portal, and where no node answers the line is
left as it was with nothing said.

## Not Shown

- Joel's own zsh on his desktop against the live node: the room
  can't run one, and his zsh's own settings (its menu, its matching
  of capitals) are not this zsh's.
- A kept check: the run in kitty was by hand and its change to the
  check was put back. Core's tests hold what the portal answers, and
  the terminal kit's check what the script does in zsh.
- `portal --socket` and Tab completing a path: with a completion of
  its own the portal no longer gets zsh's files there, and the kit
  offers nothing for an option's value yet.
- Tab after `omni mycelium session go`: omni doesn't ask the portal
  yet.
- A node slower than the second the kit waits, where Tab offers
  nothing.
