# Commands

A command here is a program of ours typed into the shell, by Joel or by an
agent: `omni`, `eero`, `mycelium`, `nix-offload` and every other one
core.nix, a machine repository or the harness builds. Each has two readers.
Joel reads it in kitty, so it's a surface like any other and is held to
[design.md][design] and [the aesthetic skill][taste]; an agent or a script
reads it through a pipe, so it's a contract, and a contract doesn't move.
[The terminal kit][kit] gives each Rust command the shape this page sets.

The page was first written from our own taste, and Joel didn't want to use
what it made. On 1 December 2026 he said our commands "really are not
intuitive in how they look when they run something" and "are filled with
noise", and that he barely used them. So [The Rules](#the-rules) are his,
from the commands he named as the ones he loves, and they win over anything
below that disagrees. The sections after them say how an answer is drawn
and what a script may rely on.

## The Models

His words, the same night: "i love ping, ip, kubectl, git, docker, lsd, quite
a bit, for different reasons. i like the combination of great outputs,
flexibility, great help, and clear organization of various CLIs. terraform
is also a decent one." kubectl and docker are the models for how commands
are grouped and helped. Each of the seven gives a rule:

| Tool      | What it's loved for                                   | The rule it gives                    |
| --------- | ----------------------------------------------------- | ------------------------------------ |
| docker    | groups with commands under them, and its help's shape | [Only a Leaf Acts][leaf], [Help][helps] |
| kubectl   | aligned tables, a typo answered, Tab completing       | [Lists][lists], [Tab][tab]           |
| git       | help for every command, "did you mean"                | [Help][helps], [A Wrong Word][wrong] |
| ip        | a thing then what to do to it, any word cut short     | [Groups][groups], [Short Words][short] |
| ping      | a plain line as each thing happens, then a summary    | [A Run][run]                         |
| terraform | what will change said before it does                  | [A Run][run]                         |
| lsd       | colour and marks that carry meaning                   | [Lists][lists]                       |

Under them sit the conventions those tools share: [clig.dev][clig], POSIX's
usage notation, GNU's `--help` and `--version`, Heroku's style guide,
no-color.org and force-color.org. Where a rule of his and one of them
differ, his wins, and the rule says so.

## The Rules

Each rule has what a command of ours printed on the night he said it, and
what the rule asks instead. Machine names in them are made up; line counts,
sizes and timings are as measured. A Before stays as he saw it that night,
though some are put right since, as omni's help is, which now lists every
noun.

### Only a Leaf Acts

"we should always type a leaf command through it to get anything but help."
A command with words under it, typed bare, and a group typed bare, print
their help on stdout, exit 0 and start nothing. What a bare run used to show
has a leaf of its own, `status`.

- **A command with no words under it is its own leaf.** `lock-screen`
  locks, and one that asks yes or no still answers by its exit.
- **A bare run a program reads keeps its answer until every reader types
  the leaf.** `system` reads `repos --json` and `net --json` today. The
  `status` leaf lands first, each reader moves to it, and the bare run
  turns to help last, each change naming the readers it moves. The last
  one moves the check's view of the bare run to the leaf, so the view
  still proves an answer rather than passing on help.
- **A bare run asked for a machine's form is never help.** Once it has
  turned, a command with words under it, or a group at any depth, typed
  bare with `--json` or a `--format` other than text, is refused with 64,
  naming its help or the leaf that holds the record. A reader of its
  record that was missed then fails loudly rather than taking help for
  one. A reader of its exit alone would still read help's 0 as done, which
  is why each is moved by name first. Help itself is still asked in a
  machine's form, as `--help --format json`.

Before, 209 lines and 19 KB in up to 2.8 s, two of its lines 2,002 and
1,183 characters long, cut here at 80:

```text
$ omni
system · read on desk

✕ machines  bad    cloud-7 is out of reach, runs no session; cloud-8 is out of r
✕ mycelium  bad    the link to cloud-7, cloud-8, cloud-9, cloud-10, cloud-11, cl
```

After, 25 lines at once, and `omni status` for how things stand:

```text
$ omni
Usage:  omni [OPTIONS] COMMAND

One command for your agents, machines, code and network

Commands:
  status      Is anything wrong, and where
  completion  Print a shell's completion script

Groups:
  mycelium    Agents: sessions, what waits on you, messages, spend
  solum       Machines: the fleet, this one's disks, devices and desk
  arboretum   Code: repositories and the checks that prove a change
  radix       Home network and accounts: devices, routers, wifi, passwords
  flumen      Logs: what the machines record as they run
  vita        Health: memory, lag, services, what died

Global Options:
      --json           Print JSON instead of text
      --format FORMAT  Print as text, json or jsonl (default text)
      --color WHEN     Colour the output: auto, always or never (default auto)
  -v, --verbose        Say more, as a failure's causes
  -h, --help           Show help
      --version        Show the version

Run 'omni COMMAND --help' for more on a command.
```

### Groups

"grouping commands into sub-commands is super useful for me so I can find
things easier." Commands sit in groups named for what
they hold, a group's children are plain nouns, and a noun's children are
what can be done to it, as `ip link show` and `docker container ls` read.

- **Three words at most** after the command's name: group, noun, action. A
  group with many children sets them under headings in its help rather than
  adding a fourth word.
- **A name keeps its meaning in plain words beside it.** A group's line in
  help opens with the plain word for it, as `mycelium` opens with Agents.
  He kept omni's Latin names ("keep the latin names!") on those terms.
- **An action is one word everywhere**, so what lists one thing lists
  every thing: `list`, `show`, `new`, `edit`, `end`, `watch`. `list` is
  typed, never implied by the noun alone, which is where his rule and
  Heroku's guide differ.
- **One word, one thing**, across a whole tree, so a typo has one answer.
- **What was typed before keeps working**, unlisted, so no script breaks,
  with two exceptions. A bare run is turned to help by
  [Only a Leaf Acts][leaf] once its readers have moved. And the word after
  a noun is only ever read as an action, never as a name, so a name someone
  else chose, as a device's on the network is, can't run one.
  `eero device Pixel` shows a device today; it's refused once `device`
  takes actions, in the change that names its readers, and a device called
  `list` is reached as `eero device show list`.

Before, `mycelium --help` listed 43 commands in one run of 88 lines, and
`omni --help` named six parts and none of the 46 nouns under them:

```text
COMMANDS
  mycelium                   the network of cells, machines and messages
  solum                      the machines and what's plugged into them
```

After, every level names what is under it:

```text
$ omni solum
Usage:  omni solum COMMAND

Machines: the fleet, this one's disks, devices and desk

The fleet:
  machine     The machines your agents run on
  file        Files on another machine

This machine:
  disk        Disk space and what guards it
  device      What is plugged in or paired
  boot        How it started, and what failed
  firmware    Its firmware and settings
  screen      The screen and its lock
  light       The desk light
  keyboard    Keyboard layers and flashing
  launcher    Any place or row the launcher holds
  dictation   Typing by voice
  capture     Screenshots and the camera
  call        Whether a call is on
  location    Where this machine is

Run 'omni solum COMMAND --help' for more on a command.
```

### Help at Every Level

"useful help is vital." Every command and every group answers `-h`, `--help`
and `help` with the same layout, docker's, in this order:

1. `Usage:` and the line to type, in POSIX's notation: `[ ]` for what may be
   left out, capitals for what he fills in.
2. One line saying what it's for.
3. `Commands:`, then `Groups:` or headings that name what each set holds, a
   line each, in Sentence case with no full stop: the word, then what it
   does.
4. `Examples:`, lines that run as written. A leaf has at least one; a level
   that lists commands has them where its lines don't say enough.
5. `Options:`, the command's own, then at the root `Global Options:`, the
   ones every command takes. "global options and command specific options
   are useful."
6. One closing line naming the next help to run.

- **One screen:** 24 lines of 80 columns for any level that lists commands,
  and 32 for the root, which alone carries the global options. One that
  outgrows it sheds its examples first, then sets its commands under groups
  of its own. A leaf's help may run longer, never wider.
- **An option's words say what it does**, as a sentence would: "Print JSON
  instead of text", "Show help". A value is a capital word, and its choices
  and its default are in the words.
- **Global options are taken wherever they stand before a `--`**, ahead of
  the leaf or after it, as kubectl's are; what follows a `--` is the
  leaf's own. Help lists them once, at the root, and a leaf's help closes
  by naming the root's.
- **Exit codes leave the text**, and stay in `--help --format json` for
  scripts. A person reads what went wrong in a failure's own three lines,
  and looks a code up in [Exit Codes](#exit-codes)' table.

Before:

```text
OPTIONS
  --format text|json|jsonl   the answer's form; --json is json
  --color never|always|auto  whether to ink; NO_COLOR and FORCE_COLOR too
  -h, --help                 this
  --version                  its version

EXIT
  0 done · 64 asked wrongly · 69 the command it runs isn't on this machine
  N N the command's own code, since omni becomes it
```

After:

```text
$ omni solum machine --help
Usage:  omni solum machine COMMAND

The machines your agents run on

Commands:
  list        List the machines that are up, with their load
  offer       What a provider could make
  balance     How evenly the machines carry work
  update      Take this machine to the newest main

Examples:
  omni solum machine list
  omni solum machine list --all     Stopped and unreachable machines too

Run 'omni solum machine COMMAND --help' for more on a command.
```

### Lists

"text alignment is vital." A list is a table, kubectl's: a head in capitals
over each column, columns aligned by space, one record a line so `grep`
keeps a whole record, sorted by name.

- **It shows what is live**, and `--all` adds the rest, as `docker ps` does.
- **A state is a word**, and on a terminal it wears its mark and colour, as
  lsd's listings do, set by [Colour and Marks](#colour-and-marks).
- **Figures line up on the right**, words on the left. A unit every row
  shares sits in the column's label, as [How It Reads](#how-it-reads) sets.

Before, bare `omni` gave each machine four lines, three of them the
same for every machine it couldn't reach, and `omni machines` printed 77 KB
of JSON on two lines:

```text
✕ machine cloud-7  bad   is out of reach, runs no session
  cloud-7 cells          none busy or idle
  cloud-7 network        not seen on the home network
  cloud-7 code           not read from here
```

After, set here without the mark and colour a terminal gives each state:

```text
$ omni solum machine list
NAME     STATE     BUSY  IDLE  MEMORY GB  DISK FREE GB
cloud-1  ready        0     1        173            48
cloud-2  ready        0    11         86            47
desk     strained    35    26         62           179
laptop   ready        1     2         48           177
```

### A Run

A command that does something says each thing as it's done, a line each,
and closes with one line summing up, as ping does. Every line of it, the
closing one too, goes to stderr, where [The Convention](#the-convention)
puts what's said on the way and what changed; stdout stays for an answer
that was asked for, as the record `--json` gives. On a terminal each line
wears the mark [Colour and Marks](#colour-and-marks) gives it. A step that
fails ends the run with a failure in its three parts; the closing line
still counts what was done, what failed and what was left untried, so he
knows what to run again, and the exit is the failure's. One that changes
more than one thing says what it will change before it does, as terraform
does: `--dry-run` prints that and stops. What it would change is then
the answer asked for, so it goes to stdout, and `--json` gives it as a
record.

Before, `cadence axes` and bare `spend-watch` each said nothing for 45 s.
After, as it reads through a pipe:

```text
$ omni solum machine update
main is at 3f8d72a, 14 commits past this machine's 1e6657e
built 3f8d72a in 3 m 12 s
switched to 3f8d72a

1 machine updated, 0 failed, in 3 m 40 s
```

[Waiting](#waiting) sets the line a single long step draws while it runs.

### A Wrong Word

"obvious typos getting reported and alternatives offered is super useful."
A word or an option the command doesn't take is refused before anything
starts, with exit 64, in the three parts every failure has: his own word
and where it was read, the nearest word there is or else the words there
are, and the corrected line to run. Only a word help lists is offered as
nearest, and never a one-letter option for another letter, as `-v` for
`-a`, which is another option and no slip of it. It's looked for at
that level first, then through the whole tree; with none near, the last
line is the help to run.

An option is the leaf's that it declares, or a level above it on the way
down does, or its usage line spells. One that no level of the command
declares is refused before the leaf starts, in the kit's words and never
the command's own, with the nearest of the leaf's and of the ones every
command takes. The kit refuses only what help can vouch is stray, since a
command refused wrongly never starts: an option another leaf declares is
left to the command, whose reading may take it at this leaf too. The
command refuses that one itself, or says its help lists every option each
leaf reads (the kit's `lists_every_option`), and then the kit holds each
leaf to its own. Either way it's refused: none is read and dropped, or
taken for a word.

Three kinds of command read their options themselves: one that hands its
words on to another program; one that stands in for another's program,
which is typed as that program is and has to refuse as it does (the kit's
`reads_its_options`); and one with no subcommands, after a word its help
gives no argument for, as a daemon's `serve` shown in an example alone.

The corrected line is run as it reads, so it's whole or it's a help. Whole,
it says back everything he typed with the one word put right: an option
before the word as much as what followed it, the form he asked for, and
the help or the version he asked for, each word quoted so that a shell
pasting it runs nothing more. A line that left an option out would do
something other than he asked, and one that left `--help` out would run
what he only asked about. Where it can't all be said, the last line is
the words of the command he meant, ending `--help` if he typed anything
more, so that nothing runs short of what he asked: where the nearest word
is found elsewhere in the tree, since what he typed around it was for
another level; where words follow `--`, which are the command's own to
read; where the nearest word is a group and no command follows it, which
would answer only its help; where it's a stand-in and a shared flag was
typed, which said back after its words would be the program's; and where
the words may be private.

A command whose words may be private, as a password's entry or a reason
given to an option is, is marked so, and its refusal says back nothing
that was typed: not the word, not a name before it, not what followed it,
not an option's value. The nearest word is still offered, being the
command's own, with a name given as what it's called, as `ENTRY`. A word
mistyped above a marked level is the command's own to say back, but where
the nearest word names that level, or one that holds it, what was typed
around it was most likely meant for it, so that's left unsaid too, as is a
line holding an option that a marked level takes, wherever it was typed,
or one no level knows, which may be that option mistyped.

Before, the nearest wasn't offered, and an option's refusal, its first
line cut here, named a command he hadn't typed; `repos frobnicate` took
28 s to refuse:

```text
$ omni cels
✕ no command called cels
  the commands are mycelium, solum, arboretum, radix, flumen and vita
  try  omni --help

$ omni cell list --frobnicate
✕ unexpected argument '--frobnicate' found tip: to pass '--frobnicate' as a value, use
  try  mycelium cells --help
```

After:

```text
$ omni solum mahcine list
✕ no omni solum command called mahcine
  did you mean machine?
  try  omni solum machine list

$ omni mycelium session list --frobnicate
✕ omni mycelium session list takes no --frobnicate
  its options are --all and --mine
  try  omni mycelium session list --help
```

### Short Words

Any word help lists may be cut short while it stays the only listed word
it begins, as `ip a` is `ip address`. A whole word always wins, listed or
not, so `show` is never read as a cut of `shows`. A cut that fits several
is refused, naming each. Only the tree's words are cut, never an option or
a name, nor the word straight after an option no level takes, which is
most likely that option's value, so the option is what's refused. A cut is
for a person at a terminal: where stdin isn't one it's refused, naming the
whole word, so no script or agent comes to depend on a cut that a new
command can end or a renamed one can move. The line to try there spells
every cut in it whole, so it's refused for no second one. A page spells
every word whole too.

Before:

```text
$ omni cell lis
✕ no command called lis
  did you mean list?
  try  omni cell --help
```

After, `omni so ma li` is `omni solum machine list`, and:

```text
$ omni s
✕ s is short for both status and solum
  a short word has to fit one command
  try  omni --help
```

And from a script, or an agent's shell:

```text
$ omni so ma li
✕ so is short for solum
  a short word is read only at a terminal, so no script depends on one
  try  omni solum machine list
```

### Tab

"tab completion is vital." Every command with words under it has a
`completion` leaf that takes the shell's name, as kubectl's does:
`omni completion zsh` prints its zsh completion, which its module installs.
A command that is its own leaf gains no word
(`Help::completes_itself_with`): its completion is written as it's built,
as the portal's is, and installed the same way. Either is written from
the declaration its help is, so the two can't differ.

- **Words and options come from the declaration**, each with its meaning.
  They read no state, so they're offered within 100 ms. An option's value
  is offered the words the level the line stands at spells for it, and
  joined to its option where it's typed that way: `--color=al<Tab>`
  offers `--color=always`.
- **A value is asked of the command**: a machine, a session, a device. It
  answers from what it holds within a second, which it's told
  (`Asked::within`), or offers nothing. A command says it knows its
  names where it asks to complete (`Help::completes_with`), and is asked
  where the line takes a name its help can't spell, as the `<name>`
  after `eero nodes`. It gives one value a line, leaving out any that
  holds a control character. A
  value may be a stranger's, as a device's name is, so it's offered
  without a character the kit draws nowhere, as one that turns a run of
  text around is, and not at all where it would begin with a dash, as
  a device named `--help` would, since that's read as an option: the
  word put on the line is the word read. And
  the script never evaluates one: each goes to the shell's own completing
  function, which quotes it as it's put on the line, as zsh's `compadd`
  does, or is quoted by the script where the shell's doesn't, as in bash.
- **The script holds no words of its own.** On Tab it gives the command
  the line as far as the word being typed, and offers what the command
  answers: what help lists there, in help's order, so an old word that
  still answers is never offered. No word typed is said back.
- **A word cut short before the cursor is read** as it will be when the
  line is entered, since a person typed it, wherever the script runs:
  `omni so <Tab>` offers what `omni solum <Tab>` does.
- **A line that is another command's is that command's to answer.**
  Past an action omni's words are the command's it runs, so Tab there
  is asked of that command where omni's table says it completes
  (`completes`), by the same asking, about the words a run would give
  it: `omni mycelium session go <Tab>` offers what `portal <Tab>` does.
  Where the table doesn't say so, or the command isn't on the machine,
  Tab offers no word of the command's there: only omni's shared
  options, once a dash is typed.
- **The leaf prints a script and no record.** Asked for a machine's form,
  as `omni completion zsh --json`, it's refused with 64, as a group typed
  bare is, so a program that reads a record never takes a script for one.

Before, omni had none, and `omni completion` was refused. After:

```text
$ omni solum <Tab>
machine    -- The machines your agents run on
disk       -- Disk space and what guards it
device     -- What is plugged in or paired
```

Before, eero kept a script and a walk of its tree of its own, beside the
kit's. After, the kit walks it, and eero answers only for its names:

```text
$ eero nodes <Tab>
Hall     -- eero Pro 6, gateway
Study    -- eero Pro 6
```

### Every Line Is an Answer

"making sure that the output is clean and understandable and not a mess is
vital." A line is there because he asked for what it says. Nothing is told
twice, nothing points elsewhere, and no line needs its author to read it.

- **No footer of other places to look.** That is help's work.
- **No line past the terminal's edge**, as
  [Width and What Gives Way](#width-and-what-gives-way) sets.
- **A count says what it counts**, in words he'd use.

Before, bare `omni` closed with a table of three other places to look, and
`omni ask list` counted things without saying what they were:

```text
DEEPER    COMMAND            SITE                                   LAUNCHER
machines  mycelium machines  http://sites.localhost:8484/mycelium/  Agents › Networks › Machines

p Agents          13
r History  1048 kept
```

After, the table is gone, since help says where things are, and each count
is a line naming what it counts.

### Quick

"it needs to be light and quick." Help, a refusal and Tab's words read no
state, so on his machine they answer within 100 ms. A `status` leaf answers
within a second on his machine at rest, and names a source that's late
rather than wait for it, with what that source last gave and how old it is
where one is kept. A source too slow ever to answer inside the second is
read on its own time, by a daemon or a timer that keeps its last answer,
since a run that ended it each time would never hear from it. Any other
leaf answers within a second, or says within 100 ms what it's waiting on.
A shared builder is slower than his machine, so the bar a check can hold
there is a second for help, at its best of three.

Before, bare `system` took 23 s, bare `repos` 12 s and bare `omni` up to
2.8 s. After, each is help, at once, and the `status` leaf under each keeps
to the second.

## Not Yet Kept

The rules were written on 2 December 2026, ahead of the commands. The kit
now draws help as [Help at Every Level][helps] sets it, answers a group
typed bare with its help and puts a wrong word's line right, and the check
holds every command on it to those. It reads a word cut short too, which
no check point holds yet. What still stands against a rule is listed here,
each put right in the change that makes its rule true:

- [Only a Leaf Acts][leaf]: the commands [the waiting list][waiting]
  names under `bare`, which still act typed bare, as the launcher does,
  or answer their help there without being marked as groups;
- [A Wrong Word][wrong]: an option. The kit refuses one no level of the
  command declares, but a mistyped option's last line is the help that
  lists it, where the rule gives the corrected line, so the check's
  `wrong` point types a mistyped word and never an option. One that
  another leaf declares starts no command, as the check's `options`
  point holds, but is refused in the kit's words only by one that says
  its help lists every option, as jobs-broker, collector and shaper do:
  the rest refuse it in their own, or the line for another reason, until
  each has read its leaves against its help and says so, when the kit
  holds every leaf to its help unasked. A command says so only once each
  option its units pass is in its help, which the same point holds of
  the units and the Mac's jobs it reads and of no other.
  And a command whose words its help doesn't declare, as one
  that only lists its commands, still refuses an option in its own words;
- [Lists][lists] and [A Run][run]: eero's pages and cadence's, which look
  a state's mark up themselves and so still draw it into a pipe as onto
  a terminal. The kit's own rows, notes and waits wear one on a terminal
  alone;
- [Short Words][short]: a command that reads its own words, as those
  [the waiting list][waiting] names under `wrong` do, where the kit reads
  a cut only at a level whose subcommands are declared to it;
- [Tab][tab]: the kit completes a command whose help asks it to, in zsh
  alone, and only passwords, omni, eero and the portal do yet: every
  other command's completion is still written by hand, or it has none. A
  value is asked only where a line takes a name, of a command that says
  it knows its names, which only eero and the portal do; an option's
  value is never asked for, so Tab offers there only the words the
  declaration spells out. Each module still installs its command's
  script itself;
- [Subcommands](#subcommands): a thing spelt as a plural that lists when
  typed bare, by [Groups][groups] and [Only a Leaf Acts][leaf];
- [One Command](#one-command): a noun that is a tool's whole command
  running typed bare, by [Only a Leaf Acts][leaf]; a noun that shares its
  part's name, and one two parts hold, by [Groups][groups]' one word, one
  thing; and omni becoming the command it runs before a leaf's option is
  read, so that the command refuses it under its own name, by
  [A Wrong Word][wrong].

A new command is built on the kit, marks each level that holds commands
as a group, and keeps the check's points from its first commit. No check
holds [Groups][groups], [Lists][lists], [A Run][run] or
[Every Line Is an Answer](#every-line-is-an-answer) yet, nor
[Quick](#quick) past help's own second, so they're held at review: a
change that adds a command says how it keeps each.

The `commands-agree` check holds
[the points it lists](#when-a-command-doesnt-agree-yet). A rule joins the
check, as a point, where a command's own run can show it kept, and stays
at review where only a reader can judge it, as
[Every Line Is an Answer](#every-line-is-an-answer) does. The commands
that break a new point go on [the waiting list][waiting] by name, once, in
that change, and after it the list only shrinks. When every rule is held
and every passage rewritten, this section goes.

## The Convention

Under the rules, these are the points held today, for both readers of a
command. The terminal kit's tests hold them for
every command built on it, and the `commands-agree` check holds every
command to the kit, as [When a Command Doesn't Agree Yet](#when-a-command-doesnt-agree-yet)
says:

- **Answers:** stdout carries the answer and nothing else: the records, the
  value asked for, or the JSON. Everything said to a person on the way,
  progress, warnings, what changed, an error, goes to stderr.
- **Formats:** `--format text|json|jsonl` chooses the answer's form, and
  `--json` is `--format json`. `text` is the default, into a terminal or a
  pipe alike; a pipe changes how it's drawn, never what it is.
- **Inks:** colour follows `--color`, then `NO_COLOR`, then
  `FORCE_COLOR`, then whether the stream is a terminal, each stream on its
  own. A line wears its mark on a terminal and wherever there's ink, and
  a failure everywhere.
- **Helps:** `-h` and `--help` print the help to stdout and exit 0,
  whatever else is on the line, and never start anything; `help <command>`
  does the same for a subcommand. `--version` prints one line. A command
  run for a person declares its help, which `--help --format json` prints
  for the check to read.
- **Exits:** with a code from [the table](#exit-codes), and only those.
- **Fails in three parts:** what failed, why, and what to do, as
  [Errors](#errors) sets them.
- **Waits visibly:** anything that takes longer than a moment says so on
  stderr, and draws nothing in motion off a terminal.
- **Completes:** a command with subcommands or named values gives zsh its
  completion, installed by its module.

## Two Readers

clig puts people first and machines second, and Heroku's guide says the
same. Here neither waits for the other, because each gets its own form:

- **The text form** is free to get better. It's judged by the aesthetic,
  changed whenever a change is clearly better, and never parsed by
  anything of ours. A script that needs a fact asks for JSON.
- **The machine forms** are schemas. They change only by adding: a field
  is never renamed, retyped or removed without a new version.

The text form still reads well through `grep`, since Joel pipes it:
every line that holds a record says which record it is, as a table's row
names its thing, so no line depends on a heading above it (Heroku's
`heroku regions`). Into a pipe it draws no colour, no motion and cuts
nothing short, since a pipe has no width to fit.

An agent reads the text form too when it runs a command for a person,
so it's written to be read by one: plain words, no escape codes in a
pipe, nothing only its author understands. An agent that keeps or acts
on a fact asks for `--json`.

## Formats

| Format  | What stdout holds                                           | For                       |
| ------- | ----------------------------------------------------------- | ------------------------- |
| `text`  | the answer laid out for a person, as [How It Reads][reads] sets it | Joel, and an agent reading for him |
| `json`  | one JSON object, the whole answer                           | a script, an agent        |
| `jsonl` | one JSON object a line, as each part is known               | a stream, a long run      |

- **One object, never a bare array**, so a field can be added beside a
  list (`{"schema": ..., "items": [...]}`). Pretty-printed into a terminal,
  one line into a pipe, as gh's `--jq` does.
- **Every object names its schema**: `"schema": "<command>.<answer>/<n>"`,
  such as `"launcher.show/1"`. The number rises only when a field
  changes meaning or goes; adding one keeps it.
- **Lines are typed**, as ripgrep's and cargo's are: each `jsonl` line is
  `{"type": ..., ...}` and the last is `{"type": "end", ...}`, carrying
  the outcome and the exit code, so a reader knows the stream finished
  rather than broke. A command with nothing to stream answers `jsonl` with
  its `json` object as the one line before `end`.
- **Facts, never words.** Keys are snake_case and say their unit
  (`elapsed_ms`, `size_bytes`); times are RFC 3339 with their offset;
  states are lowercase words from the [glossary][glossary]; a field the
  command can't know is `null`, never missing, so every record of a kind
  has one shape. Nothing in JSON is a sentence written for a person, but
  an error's three parts.
- **Bytes stay bytes.** A path or a value that isn't UTF-8 goes under
  `bytes`, base64, beside `text`, as ripgrep keeps them, rather than being
  lost to a replacement character.

A command may offer a form of its own beside these, named for what it
is, as spend-watch offers `markdown` and `csv`; it never renames one of
the three. `--format` applies to the answer, and to help for the check;
version and completion are always text.

## Streams

stdout is the answer, stderr is the conversation (clig, and Heroku's
"actions are displayed on stderr"). Under `json` and `jsonl`, stdout holds
JSON alone from its first byte to its last, and an error is written to
stderr as JSON as well, so an agent learns why without reading words:

```json
{
  "schema": "error/1",
  "kind": "try-again",
  "exit": 75,
  "what": "couldn't reach the builder",
  "why": "connection refused after 10 s",
  "try": "nix-offload there --here-when-idle . checks.x86_64-linux.example-nixos"
}
```

stderr isn't a log. It carries no levels (`ERROR`, `WARN`), no times and
no module paths; `--verbose` adds detail and a command's journal or log
file keeps the rest. Where stderr is the journal's own stream, as a
unit's is (`JOURNAL_STREAM` names it), the kit opens each line of a
failure with `<3>`, sd-daemon's mark for an error, so `journalctl -p err`
finds it; journald takes the mark off.

## Colour and Marks

Ink is decided for each stream on its own, first match winning:

1. `--color=never|always|auto`, the flag, as clig and jj give it.
2. `NO_COLOR` set and not empty: none ([no-color.org][nocolor]).
3. `FORCE_COLOR` set and not empty: ink, even into a pipe
   ([force-color.org][force]). `NO_COLOR` wins over it, as bixense's merge
   of the two asks, since being asked for none is the safer reading.
4. The stream is a terminal and `TERM` isn't `dumb`: ink. Otherwise none.

Where there's ink, it's the theme's, read at each run from
`~/.config/jitsusama/theme.json`, so a theme switch reaches every command
without a rebuild:

- **Colours, never values.** A command names a colour (text, strong, muted,
  alert, warning, success, and the mark kinds action, program, machine,
  person and voice), never a colour's value or an ANSI number, as jj names
  labels.
  It's drawn in 24-bit colour where `COLORTERM` says the terminal draws
  it, kitty among them, and otherwise in the one of the terminal's sixteen
  colours holding the colour's pigment or near it, as the console and the
  guide read a theme ([nearest.nix][nearest]).
- **Colour goes on marks, never on text** ([Colour][colour]). Text keeps
  to text, strong and muted; a mark wears its kind's hue or its state's:
  done in success, failed in alert, caution in warning. The accent is
  where the keys go, so a command uses it only on its own question's
  prompt, while it waits for an answer.
- **Nothing told by colour alone.** Every state colour comes with its
  mark, so the form reads the same with `NO_COLOR`.
- **A line's mark is the terminal's.** Into a pipe where no ink was asked
  for, a list's row, a note and a wait's line are their words alone, from
  the first column, so a program reading a line starts at what it says:
  the state is a word either way. `--color=always` and `FORCE_COLOR` ask
  for what a terminal shows, and get its marks too. A failure keeps its
  mark on every stream, and so does a wait that failed, since the mark
  is what says the line is one.
- **Marks by meaning.** A mark is looked up in the theme's table
  (`jitsusama.theme.marks`) by what it means, never typed. On the console,
  `TERM=linux`, and where the theme can't be read, each mark is its
  stand-in, which every font draws.
- **A mark and its space.** A mark is always followed by one space, and
  takes two cells: kitty draws a Nerd Font mark whole only when a space
  follows it, and a list's text then starts on one column whichever marks
  it wears. Where one row of a list wears a mark, every row holds its
  cells, blank where it has none.
- **Links.** A URL or a path shown into a terminal with ink is a kitty
  hyperlink (OSC 8) on the words that name it, so it opens on a click
  without being printed twice. Its words keep only the colours a pen
  inks with, reset, bold, faint, italic and a foreground colour, and a
  colour they leave open is closed inside the link.
- **Only the command's escapes.** Words a command shows are anyone's to
  set: a device's name, a network's, a path, a message from a server.
  Words drawn through the kit's pen lose every control character but
  the line break, with or without ink, a tab or a Unicode separator
  drawn as a space, the marks that set or reorder the direction of
  text, and the default-ignorable characters that draw nothing and
  shape nothing, so none can retitle the window, clear the screen, draw
  over a line or draw a name backwards. What shapes a word or an emoji
  stays (the soft hyphen, the joiners, variation selectors and a flag's
  tags), so a command that finds things by name folds those away before
  comparing, as eero does; look-alike letters from other scripts, and
  one letter spelled two ways, aren't folded. A tag character
  (U+E0020 to U+E007F) stays only where it spells one of the three
  flags a font draws by them, England's, Scotland's and Wales's:
  straight after the waving flag, the whole of its run. A run anywhere
  else, or any other after a flag, draws nothing and spells words all
  the same, which whatever reads the terminal's text would be handed,
  so it goes, and in JSON it's written as its escape. A variation
  selector still stays wherever it stands, and a run of those is not
  yet held back. The kit's layout, its wait
  and a title hold the words they're given to one line besides, a line
  break drawn as a space: a table's cell, a list's row, a fact and its label, a
  paragraph, words hung after a mark, a failure's every part, a link and
  a wait's words, so no field draws a record of its own, and none a
  line that passes for a failure's try. The kit can't tell a break a
  command wrote from one in a name it was given, so a command with
  several things to say sets each apart, or parts them with a
  semicolon. `say` writes what it's given as it is, so a
  command saying words from outside through it draws them through the
  pen or `layout::one_line` first. The JSON forms keep the words as they
  are for a program, and an agent asks for JSON at a terminal too, so
  the kit writes an answer, a stream's line and a failure's object with
  each character it keeps from a terminal as its JSON escape
  (`layout::json_escaped`), into a pipe as into a terminal. A parser
  reads the same string; what matches the bytes as text looks for the
  escape. JSON's own escapes stop at U+001F and would leave C1 controls,
  DEL and direction marks as written. A command that writes JSON by
  another road than `answer` and `line` writes it through the same, as
  `launcher` does.

## How It Reads

A terminal has one size and one face, so the [levels][levels] move onto
the cues a cell has: weight, the theme's colours, case, italic, and space
counted in cells and lines. The launcher in a terminal (`launcher show`)
was the first command set this way, and this generalises it.

| Level  | In a terminal                     | What goes at it                                        |
| ------ | --------------------------------- | ------------------------------------------------------ |
| Title  | bold, strong                      | the head: the thing the answer is about, once          |
| Name   | text                              | a row's name, a command or a flag in help              |
| Figure | text, right-aligned in its column | a fact's value, a count, a time                        |
| Words  | muted, after its name             | what a row holds, what a flag does                     |
| Note   | muted                             | a row's side, units, a hint, a time beside a line      |
| Label  | muted; a column's in capitals     | help's headings; a column's, its unit after: POWER dBm |
| Voice  | italic, muted                     | what the command says of itself: nothing found, a tip  |

- **Only the title is bold.** Weight is a level's alone, so bold never
  marks emphasis or a selection, and there's one title on an answer at
  most.
- **One strong.** Strong is the one thing the eye should land on: the
  title, or the thing a command just changed. A list of records has none
  but its title.
- **Fewer cues than a page.** Name and Words differ by colour alone, since
  the grid has no second face, so position does the rest: words always
  follow their name, a column apart.
- **A unit keeps its case.** A column's label gives its name, then its
  unit as the unit is written: POWER dBm, SPEED Mb/s, TOOK ms. The first
  word always goes up, so a label of a unit alone would read MHZ or MB/S.
  The kit keeps a later word that holds a capital, as a name from the
  world keeps its own (FROM UniFi), and the few lower-case units it
  names, such as ms and kb/s.

### Space

Space groups before anything else does ([the ladder][ladder]), counted in
cells across and lines down:

| Between                                            | Room                                    |
| -------------------------------------------------- | --------------------------------------- |
| a mark and its text                                | one cell                                |
| a figure and its unit, a name and its words        | one cell                                |
| items on one line                                  | " · ", a dot with a cell on each side   |
| columns of a table, a row's text and its side      | two cells at least                      |
| lines of one thing                                 | none: the next line                     |
| groups                                             | one empty line                          |

- **The left edge is column 0**, the terminal's own inset given by kitty.
  A row's detail sits under its text, two cells in, past its mark's cells.
- **No rules and no boxes.** A table is aligned by space, never drawn
  round (design.md turned down boxes in boxes); a head is a Label over
  its column, not underlined. Groups part by an empty line, never a line
  of dashes.
- **The side is flush right**, in one column for the whole list, as the
  launcher's rows are: aligned to the widest row, never to the terminal's
  edge, so the eye doesn't travel across empty room.
- **Prose wraps at 80.** Help and words are set at a reading measure of
  80 cells, however wide the terminal is.

### Width and What Gives Way

Into a terminal, an answer fits its width, and no line of it runs past
the edge for the terminal to fold. These choices come from setting
27 commands of 15 well-regarded tools at 60, 80, 100 and 140 columns
(git, ripgrep, gh, jj, cargo, uv, eza, ls, fd, systemd, glow, gum, dust,
duf and bat) and from what they and their guides say:

- **The width is `COLUMNS`, then the terminal's, then 80**, rather than
  the terminal's first as `ls` reads it, because neither zsh nor bash
  exports `COLUMNS`: it's in a command's environment only when someone
  asked for that width, which is how [git][git-width] and
  [man][man-width] read it. It's read once, as the command starts, as git
  does, rather than again on each resize, since an answer already printed
  can't be set again; only a program that redraws the screen, like
  `less`, follows a resize.
- **The height is `LINES`, then the terminal's**, and there's none into
  a pipe or where neither says, as on a serial line. Almost no answer
  reads it, since a terminal scrolls back to whatever ran past the top.
  It's for an answer with nowhere to scroll, as on the console a failed
  boot stops at, where what matters most has to fit the rows there are.
- **Into a pipe nothing gives way.** Each record stays whole on its line
  at any length, rather than fitting 80 as git's `--stat` does, because
  whoever reads a pipe wants a record a line ([clig][clig]), as gh's
  tables turn tab-separated and `ls` lists one name a line
  ([gh][gh-table], [ls][ls-width]). The width only lays out the text
  form; the JSON forms never change with it.
- **Prose is set at a measure** of at most 80 cells, however wide the
  terminal, rather than across its whole width as jj, uv and cargo set
  their help (lines of up to 140 cells at 140 columns), because a line
  past about 90 characters tires the eye ([Butterick][measure]). clap's
  next version caps help at 100 and glamour wraps at 80 for the same
  reason ([clap][clap-width], [glamour][glamour]). At 140
  columns an answer reads as it does at 80, with the room past it left
  empty rather than stretched into.
- **Prose wraps rather than being cut**, at whole words, and each line
  keeps the inset of the line it continues rather than starting back at
  column 0 as the terminal's own fold does, because the inset says which
  thing a line belongs to ([the ladder][ladder]). Words set once for 80
  and left to fold are the worst case: ripgrep's help, set at 79, folds
  787 of its lines at 60 columns, and glow, wrapping lines already broken
  at 80, leaves a long line and a short one in turn.
- **A word too long for its line is shortened in its middle**, rather
  than broken over two lines, where glow leaves a path whole on none, or
  left for the terminal to fold. It's shortened to the room left on its
  line where that's 24 cells or more, rather than taking a line of its
  own and leaving the word before it alone. The whole word is in the JSON
  form. A path keeps its first part and as many of its last as fit, parted at
  slashes (`~/.cache/…/tmp/build-state-48`), rather than losing its start
  as git's `--stat` and starship's prompt do, because our paths share no
  root: the head says where a thing lives and the tail names it. git can
  drop the start because every path in a diffstat starts at the same
  repository. systemd and macOS shorten in the middle too
  ([systemd][systemd-ellipsize], [macOS][apple-middle]). Any other word
  is cut in the middle by letters, `…` between its halves.
- **A table gives way by whole columns**, in an order the command writes
  down, least needed first, rather than cutting every column a little as
  gh does, because a cut cell says nothing: at 60 columns each row of
  `gh pr list` reads "Move disk-guar...", "jitsusama/dis..." and "about
  18 minu...". What identifies a record is never dropped, and the last
  column left is cut only at a whole word, ending in the theme's `more`
  mark. A list gives way the same way, as the prompt does: a row's words
  after its name, then its side, each by whole items from its end, and
  then its name.
- **A label goes above its value when room is short.** Facts line their
  values up beside the longest label whose fact fits there, whole on its
  line or wrapping in no more than half the room, and stack only a fact
  that can't over its value, two cells in, rather than squeezing it into
  a column too narrow for a phrase or cutting a word that fits whole
  under. Each fact is judged on its own, so one long one doesn't send
  short ones under their labels. Help does the same: a flag's
  words go under its name when fewer than 24 cells are left beside it, as
  clap moves them once the names take 40 per cent of the width and the
  words no longer fit beside them, which uv and cargo do at 60. Beside
  is the better form wherever it fits, since a pair reads at a glance in
  half the lines; above is how it collapses on purpose.

Widths are counted in cells, by Unicode's width, never in bytes or
characters, and a mark and its space are two.

### Figures and Words

Figures are set as [Typesetting][typesetting] sets them on the desktop,
since they're the same facts: three significant digits taking the next
unit past 999 ("370 Mb/s", "1.20 GB"), decimal sizes, a real minus,
thousands with a comma, a scale as "2×", a range as "118 ms to 136 ms",
and a moment as the desktop writes one ("15:20", "yesterday 23:40",
"28 Oct"). Durations read "2 m 14 s", their largest two units.

The words are the launcher's:

- **Plain and short.** Sentence case, no closing full stop on a line, and
  no "Error:", "Success!" or "Warning:" ahead of what happened; the mark
  says which it is.
- **Say what changed.** A command that changes something ends by saying
  what it changed, in the past tense, naming the thing ("switched to
  1e6657e"). One that changed nothing says so ("already on 1e6657e"), so
  silence never means either.
- **The glossary's words.** A thing is called what the [glossary][glossary]
  calls it, never what a daemon or a library calls it.

## Help

Help is a surface too, set in the levels above and laid out as docker's
is, by [Help at Every Level][helps]: the line to type, what the command is
for, what's under it, its examples, then its options. The launcher's, 80
columns wide, which a case in its crate holds to this text:

```text
Usage:  launcher [OPTIONS] [COMMAND]

The launcher's places, in a terminal

Commands:
  show        A place or a row, as the launcher shows it
  do          What a row does, or an act a place offers
  find        What typing words in the launcher finds
  completion  Writes a shell's completion

Examples:
  launcher                    Home, as the launcher opens on it
  launcher show machine disk  The disk's row and what it holds
  launcher do programs kitty  What Return does on kitty's row

Global Options:
      --json           Print JSON instead of text
      --format FORMAT  Print as text, json or jsonl (default text)
      --color WHEN     Colour the output: auto, always or never (default auto)
  -v, --verbose        Say more, as a failure's causes
  -h, --help           Show help
      --version        Show the version

Run 'launcher COMMAND --help' for more on a command.
```

- **The first line** is the line to type, after `Usage:`, each name it
  takes in capitals: `eero nodes NAME sqm on|off`. `COMMAND` stands in
  brackets where the level also acts typed bare, as the launcher still
  does, and without them where it's a group. A word in brackets that's
  typed as it stands, as `[changes]` after a repository's name, is
  declared so (`Help::word`) and keeps its small letters. A command whose
  line the kit can't work out says its own (`Help::usage`).
- **What it's for** is one line in the command's own words. The kit
  raises its first letter, and that of each name's words, so a command
  declares them as it always has.
- **What's under it** is listed by kind: `Commands:` holds the leaves and
  `Groups:` the levels that hold more, or a level names the headings its
  commands go under, as `The fleet:` and `This machine:`
  (`Help::heading`). Each list is a column of its own.
- **Its options** are under `Options:`, and the ones every command takes
  under `Global Options:`, which the root alone lists. A leaf closes by
  naming the root's help for them, and a level that lists commands by
  naming a command's help.
- **The codes it exits with** aren't in the text, since they're a
  script's to read. `--help --format json` holds them, in `help/1`, beside
  the line to type as `usage` and whether the level is a `group`. Its
  `options` are named as help draws them, a value's word and all, as
  `--format FORMAT`, so the flag is a name's first word. A level that
  hands the words after its name on says `hands_on`, so a reader knows
  an option among them is no longer the command's.
- **A group typed bare** answers its help and exits 0 (`Help::group`),
  by [Only a Leaf Acts][leaf], and what's true now is a leaf of its own,
  such as `system status`. Asked for a machine's form, with `--json` or a
  `--format` other than text, it's refused with 64, since it holds no
  record to give; `--help --json` still answers `help/1`. Given words
  past `--` with no command named before it, it's refused with 64 too,
  since only a leaf reads them. omni and system
  answer their bare runs in code of their own, written before the kit's,
  and their refusal names the leaf that holds the record. No bare command
  ever changes anything: a change always takes a verb.
- **A mistake suggests**, never runs: an unknown subcommand names the
  nearest one and the line put right, an unknown flag beside a bare group
  the nearest one and the help that lists it, and each exits 64, never
  warned about and run on anyway.
- **Common flags mean one thing everywhere**: `-h/--help`, `--version`,
  `-q/--quiet`, `-v/--verbose`, `-n/--dry-run`, `-y/--yes`, `--no-input`,
  `-o/--output`, `--format`, `--json`, `--color`.

### Subcommands

This is how the kit's commands spell a thing today. [Groups][groups]
replaces it: a thing is a singular noun and what's done to it is the word
after, so `eero devices` becomes `eero device list`, and today's spelling
stays as one a caller still types, but for the singular followed by a
name, which [Groups][groups] ends.

A command with subcommands answers help for each alone, at every depth:
`eero devices --help`, `eero devices -h` and `eero help devices` all give
`eero devices`'s line to type, arguments, examples and options, never
the whole command's, as `git help commit` and `gh pr view --help` do.
The kit walks the words down the tree the command declares
(`Help::subcommand`), so no command walks its own.

- **Resources read as paths**, as kubectl's do ([kubectl][kubectl]): one
  command per resource, named as its collection, so `eero devices` lists
  them and `eero devices Pixel` shows one, and what nests under a
  resource follows its name, as `eero nodes Study devices`. One word per
  resource rather than a singular and a plural beside it, because two
  commands for one thing leave a person guessing which to type.
- **The word after a collection is always a name**, before any
  subcommand, so a node called `devices` is still `eero nodes devices`.
- **The singular is an alias**, answered silently and listed once, beside
  its collection: `devices (or device)`. An old spelling a caller still
  types is a subcommand left out of help, so it keeps working and the help
  reads one way. One is matched even where its collection takes a name,
  so `spend-watch findings expect KEY` still answers beside
  `spend-watch findings KEY expect`; no listed word is. Its help is
  titled as it was typed, with no name before it, so a daemon started
  with its names first, as `location SOCKET ROOT`, keeps `location set`.
- **Actions sit on their resource**, as `eero internet sqm on` and
  `eero speeds run`, rather than as verbs at the top, because a verb at
  the top has to name its resource again.
- **A word the tree doesn't hold** is refused with 64 and the nearest
  word it does, before the command starts, even under `--help`. A name
  the command doesn't know is the command's own to refuse, with 66 and
  the nearest names.

commands-agree's `subcommands` point walks every subcommand of every
command on the kit and fails one whose help is its parent's.

### One Command

`omni` is one command over every command of ours, so Joel learns one way
in rather than a hundred names: it routes and replaces nothing, and each
command keeps its own name, help and answers. Its words are Omnipotus's,
as [the glossary][omnipotus] names them: parts, six of its eight so far,
each holding nouns, and one set of actions.

```text
omni                                 its help: status, help and the six parts
omni status                          how the whole system stands, as system status says
omni <part>                          the part's help: its nouns
omni <part> <noun>                   the noun's help: its actions
omni <part> <noun> <action> [words]  the action's command, given the words after it
```

The root, each part and each noun with actions are groups, as
[Only a Leaf Acts][leaf] has them, so each typed bare prints its help and
only an action, `status`, or a noun that is a tool's whole command acts.

- **A noun is singular, and its plural answers too**, unlisted:
  `omni mycelium session` and `omni mycelium sessions` are one word,
  listed once. It's spelled singular because its actions come from one
  set and read as `omni mycelium session new`, and because many nouns,
  such as spend, the lan and vita, have no plural.
- **A noun is listed under its part**, so help teaches one way to it,
  and typed alone it still answers, unlisted, as `omni disk show`, since
  that's how it was typed before. A noun is a line of omni's table, the
  few things a command acts on, not every word a part's contexts hold,
  and two parts never hold one noun: the table is refused when it's
  built, as it is for a part or noun taking `status`, `help` or
  `completion`, and for a program it says completes that no route runs.
- **A renamed noun or action answers by its old word**, unlisted, which
  the table keeps as `was`: `omni cell list` is `omni mycelium session
  list`, and `omni vita call` is `omni vita call-load`. A part answers
  the nouns it held before another part took them, as its `had` says,
  so `omni solum lan show` still runs.
- **A noun whose words may be private says none back**, as `unsaid`
  marks secret, whose command keeps its own words unsaid; the kit keeps
  any line walking through it unsaid, its actions' included. Since the
  kit reads the whole tree for one, omni's refusals say no shared flag
  back, and a misspelt mycelium, which holds secret, is put right to
  `omni mycelium --help` rather than the whole line.
- **A noun may share only its own part's name**, as vita and flumen do:
  then the part's help lists that noun's actions beside its other nouns,
  and `omni vita memory` is the noun's action.
- **The word after a noun is always its action**, and a name follows
  the action, as `omni mycelium session talk ABC`. Unlike a collection's command
  above, whose next word is a name, every noun takes its actions from
  one set, so a word that isn't one of its actions is a mistake, refused
  with 64 and the nearest action, and never looked up as a name; a new
  action can't change what an old line does.
- **Everything after the action is its command's**, its flags included,
  and omni becomes that command, so its terminal, signals, answers and
  exit are the command's own. A noun that is a tool's whole command, as
  the eero is in Radix, hands on every word after the noun instead. A
  `--` after the action is the command's too, kept as typed, but for
  `omni mycelium session list -- --help` exactly, which asks the
  command's own help.
  An action whose command this machine doesn't have ends 69, naming it.
- **Before the action, omni reads only the shared flags**: `--format`,
  `--color`, `--json` and `-v`, which it passes on to the command, every
  command of ours reading them, and `-h` and `--version`, which ask omni.
  Any other flag there is refused with 64, `-n/--dry-run`, `-y/--yes`
  and `--no-input` above all, so `omni -n disk clear` never runs for
  real. A refused flag is said back by its name alone, `-w` of
  `-wREASON`, since its value may be words meant for no screen; short
  flags run together are refused by the one omni won't take, `-n` of
  `-vn`, or whole where they hold only `-v` and `-h`, as `-vh`. A line
  holding a refused flag, or a word that isn't text, says back none of
  its words.
- **A route is a line of omni's table**, core's own in the omni module.
  A machine's own routes, which core can't name, wait on its next
  version. commands-agree walks omni as it walks any command: each part,
  noun and action answers a help of its own under omni's name, an
  action's saying which command it runs; that command's own options are
  in its own `--help`, which commands-agree checks where it's named.
- **A leaf's help draws the options of the command it runs.** Asked as
  text, the help of an action, or of a noun that is a tool's whole
  command, asks that command for its own help's record first, `--help
  --format json`, a second at most, and draws the flags it says are its
  own. Where the route is the command and no more, as `net devices` is,
  it draws that command's arguments too, and its examples typed omni's
  way; a route with words of its own, as `launcher show now for-you`,
  has filled some in, so it keeps omni's line for the words after it. A
  noun run whole lists the commands under its command as well. Where
  the command isn't on the machine or answers no `help/1`, as mycelium
  doesn't yet, the page says which command it runs and how to ask that
  command's own help, as it did before any was asked. The record
  `--help --format json` gives of a leaf is the table's alone, the same
  on every machine.

## Errors

An error is a conversation, not a trace (clig), and says three things in
the order they're read, the most useful last, where the eye ends:

```text
✕ couldn't reach the builder
  connection refused after 10 s
  try  nix-offload there --here-when-idle . checks.x86_64-linux.example-nixos
```

A word the command doesn't take is a failure like any other, in the same
three parts, as [A Wrong Word][wrong] shows.

- **What failed**, after the failed mark in alert: one line, naming the
  thing in the glossary's words.
- **Why**, muted: the cause as the system said it, made plain where it can
  be, under the words, two cells in.
- **What to do**, where there's something: a command to type after "try",
  or the one thing to check. A command that can't say what to do leaves
  the line out rather than guess. It's never wrapped, so it copies whole,
  and it's drawn only as it was written: one holding a name the kit
  can't draw safely that way, with a line break, a run of blanks, one two
  cells wide or a character the pen drops, is left out. Changing it
  could name another thing than the one meant, and keeping it could pad
  it to where a terminal's own wrap starts a row reading as a try. A
  word in it from outside goes through the kit's `shell_word`, in single
  quotes unless it's plain, a quote or a backslash of its own escaped
  outside them, so that word pasted into bash, zsh, dash or fish reads
  back whole and runs nothing. A name the disk guard writes as bytes,
  in its `$'…'` form, is one bash and zsh read and not every
  shell: fish refuses the line and a shell without that form reads
  another word, so neither runs anything of the name.

No stack, no `anyhow` chain and no source path by default; `--verbose`
adds the chain. Errors of one kind are grouped under one line saying how
many, rather than printed one by one.

## Exit Codes

One table for every command, so a script learns it once. Past 0 and 1
they're sysexits.h's, which about a quarter of our commands used when
this page was written, and which sit apart from the small numbers a
command passes through from a program it runs:

| Code | Kind          | Means                                                                    |
| ---- | ------------- | ------------------------------------------------------------------------ |
| 0    |               | done, or nothing was wrong                                               |
| 1    | `failed`      | it tried and failed                                                      |
| 64   | `usage`       | asked wrongly: an unknown word or flag, a value it can't take            |
| 65   | `bad-input`   | what it was given to read isn't what it reads                            |
| 66   | `not-found`   | the thing named isn't there                                              |
| 69   | `unavailable` | what it needs isn't answering: a daemon, the desktop, a builder          |
| 70   | `bug`         | it broke in a way it shouldn't, and says where to report it              |
| 75   | `try-again`   | not now: a lock is held, a builder is busy, the network is down          |
| 77   | `refused`     | not done on purpose: a guard, a permission, a question answered no or with no one to answer it |
| 78   | `config`      | its configuration is wrong, and it names the setting                     |
| 130  |               | interrupted by Ctrl+C, as 128 plus the signal                            |

A command's codes aren't in the help a person reads, by
[Help at Every Level][helps]: `--help --format json` lists them, as
`help/1`'s `exits`.

- **A question answers in 0 and 1.** A command that asks yes or no, as
  `test` and `grep -q` do (is a call on, is this commit known), exits 0
  for yes and 1 for no, and from the table for anything else, so "no"
  never reads as "broken".
- **A stand-in passes through.** A command that runs another program as
  its stand-in (a wrapper, `run` on another machine) exits with that
  program's code, and says so in its help. On the kit, its failure is
  `Failure::passed(code, what)`, whose exit stays the table's 1, and its
  help's `passes` says whose code that is, beside `exits` in `help/1`.
- **Each lists its own.** A command declares the codes it uses
  (`Help::exit`), which `help/1` lists, and the kind is the `kind` of its
  JSON error. One kept only
  to refuse, as an old name saying where its work went, never ends done,
  so it lists no 0 (the kit's `never_done`).

## Waiting

Responsive is more important than fast (clig): a command says something
within 100 ms of starting anything that may take longer, on stderr.

- **Into a terminal**, a wait is one line that rewrites in place: the
  running mark, what it's doing, and how far along it is where that's
  known, as a ten-cell braille meter over a dim track, the graph Joel
  liked on the desktop. When it's over, the line gives way to its outcome,
  the done or failed mark and what happened, and stays.
- **Into a pipe**, the same events print once each as plain lines, with no
  carriage return and no meter, so a log reads as a list.
- **A failure prints what the wait hid**: the output it was holding back,
  after the error, since that's what Joel will want next.
- **Ctrl+C says so at once**, bounds its clean-up, and a second Ctrl+C
  skips it, saying what that leaves behind.

## Asking

A command asks only when stdin is a terminal, and never needs to: every
answer can be given by a flag, `--yes` answers yes and `--no-input` makes
any question an error that names the flag. Its prompt wears the accent,
the only place a command does. What can't be undone asks once, and what
ends something asks by its name, as the launcher does. A secret is never
read from a flag, only from a file or stdin.

## The Terminal Kit

[The terminal kit][kit] is the Rust crate every command of ours builds
on, as daemons build on daemon-serve, so none keeps a dialect of its own.
It depends on serde_json and unicode-width alone, which most of our
crates hold already, since a parser crate would be most of a small
command's dependencies, as disk-guard's reading of its arguments says.
It gives:

- the shared flags (`--format`, `--json`, `--color`, `-v`, `--verbose`,
  `-h`, `--help`, `--version`), taken from the arguments before the
  command reads the rest its own way. They're taken wherever they stand
  before `--`, even as the word after another flag, so shell-preview's
  `--check --format json`, its check left out, still answers its error
  as JSON. Where a flag's value may itself be one, as a secret-asks
  reason may, the command reads past `--`, and the flag goes after it
  with its value, as `ask -- --why --help`. Where a subcommand's words
  are a person's own, as the reason after `disk-guard keeps FOLDER add`
  is, it keeps them as typed (`Help::keeps_words_as_typed`): every word
  after its name is kept, a flag for the command going before it, and
  only `-h` or `--help` as the first of them asks for its help, so a
  reason that opens with one goes after `--`. A command that stands in
  for another's program and has to take that program's `-v`, as
  git-engine takes gitstatusd's and the clipboard door's commands
  wl-copy's, lists it among its own options, and the kit then leaves it
  on the line and takes `--verbose` alone;
- the ink decision above for each stream, the theme's colours and marks,
  and whether a line on the stream wears its mark (`Pen::marked`, and
  `Pen::lead` for the cells it takes);
- help laid out as [Help](#help) says from what the command declares, a
  group's bare run answered with it, and the same declaration as JSON for
  the check;
- the walk down the words a command declares, which refuses a wrong one
  with the nearest and the line put right before the command starts, and
  reads one cut short at a terminal;
- Tab, for a command whose help asks for it (`Help::completes`): a
  `completion` leaf that prints zsh's script, and the answer to the
  script's asking, which is what help lists where the line stands and,
  where a name goes, what a command that knows its names answers within
  a second (`Help::completes_with`). A
  command that asks and can't be completed as it's declared, as one that
  hands its words on or lists, at any level that would refuse it, a
  command it doesn't declare, ends 70 saying why whatever line the kit
  reads with that help. Its own tests meet that. Where a build runs
  none, as a machine's of passwords, what stands in the way is the
  module's `completion.nix`, which runs the leaf to write the script
  installed beside the command, and so fails that build; a command
  installed without one has only its tests. A line omni hands on is
  read with a help that doesn't ask, and runs all the same;
- tables and lists set to How It Reads, fitting the width and giving way;
- words drawn without their control characters, as Only the command's
  escapes says, `layout::drawn` and `layout::one_line` for a command
  laying out its own, and `layout::blanked` where each one kept back
  is said as a space, so the words either side stay apart;
- the error's three parts, as text and as JSON, and the exit codes as a
  type;
- the wait line and its meter, drawn only into a terminal;
- a page drawn over the last, `screen::over`, for a command that
  watches something and says it afresh as it changes.

A command that isn't Rust keeps the convention by hand, and the check
holds a script to the points it can keep without the kit, below.

A repository built on core that takes core as a flake input lays the kit
beside its crate, as core's commands do: its Cargo.toml says
`terminal-kit = { path = "../terminal-kit" }`, and its Nix package puts
`core.lib.terminalKit`, the kit's manifest and source at the commit its
lock names, at that path in the crate's source. The kit and the check that
holds its commands to this page are then one version, and a new flake lock
moves both with no hash to keep in Nix. The crate's own Cargo.lock still
names what the kit depends on, so it's made again when a new kit asks for
something else. The kit is at that path only inside the build: cargo run by
hand wants a link there to a checkout of core's `modules/terminal-kit`,
and `core.lib.everyLockAgreesWithItsManifests`, which follows each path a
manifest names, wants a tree with the kit laid there too.

One that doesn't takes the kit from core's git, pinned to a commit of
main, since the kit isn't published to crates.io:

```toml
[dependencies]
terminal-kit = { git = "https://github.com/Jitsusama/core.nix", rev = "<commit>" }
```

Its Nix package then names the kit's hash beside its lock, in
`cargoLock.outputHashes."terminal-kit-0.1.0"`: set to `lib.fakeHash`
first, a build refuses it and prints the real one. It holds its commands
to this page with `core.lib.commandsAgree`, as core does, given the
commands it builds on the kit, a waiting list of its own and, as
`machine`, a machine of its own whose units start them, or as `mac` a
Mac whose launchd jobs do. Either is left out where nothing starts them:
one given that starts none fails the check, which names the one to leave
out.

Inside core, the three crates whose builds the initrd holds,
hibernate-unlock, console-font and boot-stopped, pin the kit to a commit
of main too, though by `fetchgit` in their `package.nix` rather than a
git dependency, so a change to the kit doesn't rebuild the initrd and
need the boot tests. model-relay pins it the same way, since a new build
of it is handed the running relay at the next switch, which only an
evening switch takes, so a kit change would otherwise wait for one; it
pins the test pace its tests time their steps by too, for the same
reason.
Their `Cargo.toml` keeps the path, so cargo in the
dev shell, and each crate's clippy check, still build them against the
working copy's kit: a kit change that would break any of them fails
there, not at the next bump.

A bump moves the rev to a commit of main, never a branch's, which GitHub
lets go once the branch is rebased. It sets the hash to `lib.fakeHash`
first, since a fixed-output fetch with its old hash quietly keeps the old
kit, and takes the hash the build prints. It runs the VM tests each
package's header names. Each crate has one `Cargo.lock`, which
`every-lock-agrees-with-its-manifests` holds to the working copy's kit, so
a change to the kit's own dependencies needs a bump in the same change.
And `commands-agree` holds the pinned programs to today's rules, so a kit
change that tightens them needs one too.

## When a Command Doesn't Agree Yet

The `commands-agree` check ([`tests/rules/commands-agree.py`][check])
reads every program a crate builds, and holds it to thirteen points:

- **kit:** its crate builds on the terminal kit;
- **exits:** its own code never ends the process, with `process::exit`
  or an `ExitCode` made from a number, so its codes are the table's.
  Where the body can't return, it ends with the kit's `Exit::end_now`:
  in a thread that has heard a signal, in a thread that hears an input
  end that the main thread can't wait on, and in a daemon leaving work
  under way to the build that replaced it. A daemon that finds itself
  hung may abort instead, so its threads' stacks reach the journal; a
  signal ends it then, not a code;
- **inks:** its own code spells no escape sequence and takes no colour
  crate, so its colour is the kit's decision;
- **helps:** run with `--help --format json`, it answers `help/1` under
  its own name, says nothing on stderr and exits 0 within ten seconds, and
  `--version` answers one line. The check is given each command on the kit
  built, to run it;
- **usage:** its `--help`, as a person reads it, opens with `Usage:` and
  the line to type, as [Help at Every Level][helps] says;
- **fits:** its `--help`, set in a terminal 60, 80, 100 and 140 columns
  wide, runs no line past the edge, keeps each line's inset when it wraps,
  parts no figure from its unit across lines, and reads at 100 and 140 as
  at 80, as [Width and What Gives Way](#width-and-what-gives-way) says.
  Its views, what it answers a person from a machine's state, such as its
  bare run, its status and its lists, are set at the same widths from
  stand-in state the check is given beside it, and held to the same rules
  but the last, since a table may take the room: each has to exit 0, or
  1 where its answer is that something differs, as `diff` says, so a
  stand-in too thin to show the view fails rather than passing on an
  error. A stand-in's times are written as `@NOW-N@`, set as it runs, so
  what it says happened lately reads that way, or as `@ISO-N@` where a
  log keeps RFC 3339; and the folder it's put in as `@HERE@`, in the
  view's words, its variables and its files, so a command that reads a
  fixed path or a settings file is pointed at it. A view may name steps
  to run first in the same state, as `first`, where a person would have
  run one before, such as an import before a report;
- **screen:** the help of each level that lists commands, set 80 columns
  wide, is at most 24 lines, or 32 at the root, as
  [Help at Every Level][helps] says;
- **subcommands:** each subcommand its help lists answers help of its
  own at every depth, as [Subcommands](#subcommands) says, with an
  example where it lists no commands of its own;
- **bare:** each level that lists commands is a group, its `help/1`
  saying so. Typed bare it answers its help on stdout, says nothing on
  stderr and exits 0; typed bare with `--json` it's refused with 64 and
  nothing on stdout; and none of the command's views is of a group typed
  bare, which would prove help and no answer, as
  [Only a Leaf Acts][leaf] says;
- **wrong:** a word one letter off a listed subcommand, where no name
  could stand, is refused with 64 and a try line that is the line put
  right, never its help, as [A Wrong Word][wrong] says;
- **options:** each leaf its help lists, a level that lists no commands,
  typed with an option that only another level of the command declares,
  ends 64, as [A Wrong Word][wrong] says, so none starts on such a line.
  The check types each such option, with a value where its help names one
  and a word for each argument the leaf needs. A leaf under a level that
  takes a name, as `eero devices NAME reserve`, is reached with a word
  typed for the name. One that hands its words on, which its `help/1`
  says as `hands_on`, is left alone, since any word after its name is its
  own, as a reason kept as typed is. What it proves is that the leaf
  didn't start. The code is all it reads, since a private word's refusal
  names nothing, so a leaf that ends 64 for another reason, as an argument
  it can't read or an option it needs, passes unproven: pi-packages ends
  64 for want of `--config` whatever else is typed. A line sound but for
  the option would prove more, and would be the leaf's act, run whenever
  its refusal broke. So a leaf that fails the point has started, on words
  that name nothing, in a home and a runtime folder that hold nothing.
  And each option a unit starts a command with, on the machine the check
  is given, is one the help of the level it starts lists, a leaf under a
  name among them, so a command that has the kit hold its leaves to their
  help can't refuse a unit the check reads. Those are the machine's
  systemd units, its system's, its users' and each Home Manager
  account's, and a Mac's launchd jobs, its daemons, its agents and each
  account's agents, held to the help of the command as the check builds
  it. Core gives its example laptop with nix-offload and house-report
  brought in, which it doesn't import, and with the settings found that
  add a word to a line set: cadence's owners and realm, shaper's VPNs and
  networks, a night job's bars and a site's reader among them; and its
  example Mac, with house-report's key and interface set. A line that
  only another setting brings out isn't read, so an option only it
  passes is held by nothing yet. Nor is a line a script inside a unit
  runs, but for the one sh ends on with `exec` once it has waited for the
  store or the program, or a script's own, which refuses nothing through
  the kit. Only the lines that start a command the check is given are
  kept, so a change to any other unit leaves it as built, and a machine
  whose units, or a Mac whose jobs, start none of them is refused rather
  than passed unread. `commands-agree-refuses-an-unlisted-unit-option`
  shows the reading go red on stand-in units and jobs, and on a stand-in
  command's levels it can't reach;
- **tables:** its own code pads no word to a width by hand, as `{:<10}`
  or `{name:>width$}` do, since columns padded so line up only while
  their words stay short and never fit the terminal: the kit's tables
  align them and give way to the width. A zero fill, as `{:0<3}`, sets a
  figure's digits, not a column, so it's left alone;
- **quick:** its `--help` answers within a second, at its best of three
  runs, as [Quick](#quick) says. A second is far past what help takes at
  rest, so it allows for a busy builder. The check runs it in an empty
  home with no daemon and no network to answer, so it shows help quick
  with nothing there to wait on: one that asks a daemon and is refused at
  once passes, as one that reads something quick does, and both are held
  at review.

It reads every script a Nix file outside the tests wraps as a program,
with `writeShellApplication` or `writeShellScriptBin`, too: the files its
`text` reads or runs and the strings it spells. A script is held to five
of the points by hand:

- **exits:** every exit it spells with a number is the table's;
- **inks:** it spells no escape sequence and sets no colour with `tput`;
- **helps:** run with `--help`, it opens its answer on stdout with its own
  name, says nothing on stderr and exits 0 within ten seconds, as the
  check runs it when given its package;
- **fits:** its help fits each width as a crate's does, which a script
  meets by setting its help in lines of at most 60 cells;
- **quick:** its help answers as soon as a crate's does.

A script by a crate program's own name, telling it its settings, is that
program as it's typed, so its exits and inks count as the program's.

The check reads names and never evaluates, so a wrapper says its own:

- **A name worked out in part**, as `name = "act-${name}"` over a list,
  makes a family, whatever file the wrapper reads first. Each program
  the check is given to run, or that waits, whose name fits it is one of
  its commands, and its text is read from that program as built too,
  since what each reads is worked out as its name is. Told of none, the
  family is one command, `act-NAME`, which breaks `helps` until its
  programs are given or it waits. One the check isn't told of is held by
  nothing, so a family is given whole, from the list that builds it.
- **A name not spelled at all**, as `inherit name` or a wrapper called
  with a name passed to it, is the name of the file its text reads by a
  path. Where it reads none, nothing it builds can be told to the check:
  such wrappers in a file are one command, by the file's path, which
  breaks `helps` until a name is spelled, at least the part every
  program shares, or it waits.

`commands-agree-refuses-an-unlisted-unit-option` shows both go red on
planted wrappers, and a family's programs held by name once given.

The check is given only the files it reads: each `Cargo.toml`, the Rust
under a crate's `src`, and, outside the tests and checks, each Nix file
and each script, since a wrapper's text reads scripts by their paths
(`tests/rules/commands-agree-reads.nix`). A change to any other file, and
to no command, leaves it as built. A wrapper that reads a file the check
wasn't given fails it by the file's name, so a wrapper that reads its text
from a tests folder, or from a file that isn't a script, is let through
there first.

Commands written before this page wait in
[`tests/rules/commands-agree-waiting/`][waiting], each with the points
it still breaks. The list only shrinks: a command that keeps a point takes
it off, and a new command keeps every point from its first commit. A point
that joins the check lists the commands that break it once, in the change
that adds it, and shrinks from there. A repository built on core meets a
new point when it takes that core: its own check fails then on its
commands that break it, printing after its failures the waiting list that
would hold them, and they go on its own waiting list in the change that
takes the core.

[design]: design.md
[leaf]: #only-a-leaf-acts
[groups]: #groups
[helps]: #help-at-every-level
[lists]: #lists
[run]: #a-run
[wrong]: #a-wrong-word
[short]: #short-words
[tab]: #tab
[taste]: ../modules/theme/SKILL.md
[kit]: ../modules/terminal-kit/Cargo.toml
[check]: ../tests/rules/commands-agree.py
[waiting]: ../tests/rules/commands-agree-waiting/
[clig]: https://clig.dev/
[omnipotus]: glossary.md#omnipotus
[kubectl]: https://kubernetes.io/docs/reference/kubectl/#resource-types
[nocolor]: https://no-color.org/
[force]: https://force-color.org/
[glossary]: glossary.md
[nearest]: ../modules/theme/nearest.nix
[colour]: design.md#colour
[levels]: design.md#the-levels
[ladder]: design.md#the-ladder
[typesetting]: design.md#typesetting
[reads]: #how-it-reads
[git-width]: https://github.com/git/git/blob/master/pager.c
[man-width]: https://man7.org/linux/man-pages/man1/man.1.html#ENVIRONMENT
[gh-table]: https://github.com/cli/go-gh/blob/trunk/pkg/tableprinter/table.go
[ls-width]: https://www.gnu.org/software/coreutils/manual/html_node/General-output-formatting.html
[measure]: https://practicaltypography.com/line-length.html
[clap-width]: https://docs.rs/clap/latest/clap/struct.Command.html#method.max_term_width
[glamour]: https://github.com/charmbracelet/glamour
[systemd-ellipsize]: https://github.com/systemd/systemd/blob/main/src/basic/string-util.c
[apple-middle]: https://developer.apple.com/documentation/uikit/nslinebreakmode/bytruncatingmiddle
