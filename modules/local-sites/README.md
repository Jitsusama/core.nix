# Local Sites

Joel's local sites, served on this machine alone at
`http://sites.localhost:8484/`: the documents sessions write under
`~/.local/share/jitsusama/sites`, the home built from their rows
([`home/`][home]), and the live sites, each page fed by the daemon that
holds its data.

The server is a Rust program, `local-sites` ([`src/main.rs`][main] says
how). A page reads a feed at `/feed/<name>`, a WebSocket over which it
speaks the daemon interface every daemon here speaks
([`docs/daemons.md`][daemons]). The server holds one watch on the daemon
for each kind any page reads, and tells every page and tab from it. While
the daemon gives no answer each is told the watch is broken, why and
since when; a later try that ends for another reason tells them why
again, since the same time, and one that ends for the same reason tells
nobody. A daemon whose socket takes no connection for five seconds, or
that takes it and is silent as long, is said broken too, until it
answers, and a reason that changes again within ten seconds of the last
is held back. Where the machine gives the server no thread for a
connection, a watch or an ask, it says so in words and serves on.
A page sees only the kinds and fields its feed declares in
`jitsusama.local-sites.feeds`, and acts only where the server served it
under its acting name, `http://live.localhost:8484/`, on which it serves
the live sites and never a document, and only by an act its feed names
there. The node's feed names eight, for the map: a session paused,
resumed, parked, woken, stopped and closed (`AGENTS.md` says how, and
what that doesn't stop), each asked of the node of the machine the
page is served from, which steers the session wherever it runs; and a
session talked to, his words typed on the map's own line, or answered
by a pick of a choice it offers, each asked of the launcher's daemon,
the feed `agents`, which has the node mark his words as a page's. That
feed says what he said to each session and what it said back, so the
server feeds it to none but a page that may act. A node or a daemon
from before an act refuses it in words, which the map says whole. net's
feed names one, `home`, for the home page: a device of the house set,
pressed, or its app opened or closed, as the launcher's rows do, which
the server writes as net's own ask, a door unlocked only once the page
marks it sure at a second press. Its line is `{"id", "ask": "act",
"act": "home", "do", "device"}`, with `"control"` and `"to"` for a
`set`, `"key"` for a `press` and `"app"` for an `open` or a `close`;
each word is ASCII letters, digits and a few marks, refused by its
field. The server drops the sure mark before it asks, since net opens a
door for a program of his own, which the server is, and refuses one
from a session's command; so the server asks an unlock only of a
browser proven within the last minute, once. A ticket taken sets a
cookie, `proven-freshly`, kept a minute, which an unlock spends, and one
without it is refused under the code `unproven` and proves its browser
again (`src/proof.rs`). The harness never carries either cookie into a
browser a session drives. It answers `{"id", "acted": {"act": "home",
"device"}}`, or net's error in net's own code and words. net has
seventy-five seconds, since a thermostat's write and a TV's standby
take many, and one act per device waits at a time; a server that
proves no browser takes no `home`, as it takes no talk and no answer. The
server keeps a line in its journal of each act asked, taken
or not: the act, the session, the origin that asked and what came of
it. A page's `hello` is answered with the acts it
may ask now, as `acts`, none where it is barred; and a page barred only
by the name it was served under is told the origin that may, as
`acting`, so it can go there (`kit/act.ts`). On Linux the server takes an
act only from a browser proven as Joel's (`src/proof.rs`): it keeps a
word in `~/.local/state/local-sites-word/`, and a page whose browser
doesn't hold it is told `prove` in its `hello`, the link `sites-prove:`,
which it follows by itself. The desktop hands that link to
`local-sites --config FILE prove`, which lays a ticket beside the word
and opens it in the browser; the browser then keeps the word as a cookie
for 400 days, through its own restarts and the server's, and the page
draws its acts. The word kept before the harness held proving cookies
back from the browsers sessions drive is removed and made anew, so a
copy taken then proves nothing. The server answers only its
own names on
loopback, and opens a feed only to its own pages.

A live site is TypeScript on the kit, built by Nix: [`site.nix`][site]
typechecks it at its strictest, runs its tests and compiles it beside its
page, so a site that doesn't hold never reaches the server. A site's
source sits at `modules/<name>/site/`, served at `/<name>/`, and
[`home.nix`][module] mounts it with the feed it watches and declares its
row in `jitsusama.local-sites.rows`, which the home lists in place of any
row `sites.json` has at its path, so what the home says of a live site is
built with it. The home writes every row it lists, the declared ones as
declared, into `rows.json` beside it, for the readers of a row's `homes`
(the system daemon's, the web-design skill's and Code's). A switch refuses
declared rows that give one kind two sites as its home, a pattern the
readers would drop, or one kind two different patterns on one site: the
skill's reader calls the first two a fault, the readers take only a kind's
first pattern without a word, and the daemon can take a site's links away
silently
([`rows-homes.nix`][rows-homes] says when). It refuses a declared row with
no name too, or one whose path leads off the sites, since the home's
builder would refuse either only as the machine switches. A kind a declared row is home to
stays its home: the home leaves a recorded row's claim on it out of
`rows.json`, and says so, in its log and
in `rows.json`'s `taken`, which the skill's reader names. Each reads
`rows.json` first and `sites.json` only where it's missing, so `sites.json`
keeps only the rows nothing declares; a session's edit to a live row there no
longer reaches the home. A home rolled back
to before `rows.json` leaves the last one in place, so remove it then, or
its readers keep its rows. A row of `sites.json` the home can't read, one
with no path, name or kind, of a kind it has no word for, with `pages`
that are neither an object nor null or a page that is one of the home's
own files, is left out alone and named in its log with why, and every
other row is built; the line the home says as it builds counts the rows
left out. A record that isn't JSON, or holds no list of sites, keeps the
last build, and the build passes; where no home is built yet it builds one
with none of the record's rows, saying why, and passes too, so no machine
is left without a home. Five faults of what sessions write
fail it instead, each said in one line, by a code the builder keeps for
them, so the home's service fails: a record that can't be opened, which
keeps the last build where a home was built before and, where none was,
leaves the home built all the same, of the rows declared; a record with
rows of which none can be read, which does the same; and a link in the
documents that leads a declared row to one of the home's own files, which
is named, the row listed with no strip written through it; whatever
in the documents stands in the way of a file of the home's own, a folder
of its name among them, which is named and passed over, every other file
written, the builder saying in its own words what stands there and, last,
how many it passed over, that each stays so until what is in its way is
moved, or, where a fault is nothing standing at a name, until what stops
each is mended,
and that `systemctl --user start local-sites-home` then builds it again;
and documents this account may not write at all, which are said in one
line, nothing written, where a file of the home's own would change: a home
already as it would be written passes there, touching nothing. A file of
the home's own that isn't UTF-8, or that
is a pipe or a link, is written over, and each build makes its copies
new, through no link, under a name of its own, so one the path unit
starts beside a switch's takes nothing of the other's, and takes away a
copy it can't finish. Nothing in the documents is read unless it is a
plain file, so a record or a page that is a pipe, a device or a folder is
said and never waited on, and no more of a record than 4 MB or of a page
than 32 MB, so one that says it is vast is said as too large and never
read, nor is a strip written that would take a page past it. A build that
TERM or HUP stops, by one signal or two close together, takes away the
copy it was making, says in one line that it was stopped
and ends as that signal ends a program, which the home's unit names as a
clean end, one started ignoring HUP going on past it, and
one that writes a file takes away the copies of it that builds killed
outright left, each by its build's number, never a running build's. A
switch goes on past that code alone, saying
in a line of its own that the home wasn't built and the last one still
serves, or that no home is built yet, or that it was built past what the
builder said, and that
`systemctl --user start local-sites-home` builds it again once what the
builder said is mended: the path unit builds only when `sites.json`
changes, which moving what is in a file's way never does. Any other
failure of the builder is the machine's own, and ends the switch at the
home's step. Nothing a session puts in the documents ends one, and a
session can make a fault nobody listed, so of the faults the builder
meets under the documents only those the machine is shown to have made,
met writing on the documents' own filesystem, are the machine's:
the builder ends as on any fault of its own, and says last, after
Python's own words, one line naming the file, what the system says and
the command that builds the home again, and a switch says after it that
the switch itself, half applied, is the one to run again. Being refused
is never among them: whose fault a refusal is can only be looked for
after it, in a mode a session may have changed by then. Nor is a fault
in a folder on another filesystem, which a session that mounts one at
its site's folder chooses: every file is made, moved and taken away
through its folder held open, and that folder's device is the one told
from the documents'. Every other fault is passed
over: the ones named as the sessions' in the table below in the
builder's own words, and any other in the system's, as not a fault the
home knows, a refusal it can't tell whose, or a fault not shown to be on
the documents' own filesystem, so nobody is told that the documents are
clean, nor that the fault is the sessions'. The record is read wherever a link at its
name leads, out of the documents too, and is not held in as a page is:
a read's fault costs a line whatever it is
([`home/laying.py`][laying] tells the faults apart,
`home-tells-whose-fault-it-is` holds each row, and
`home-minds-its-copies` what a build does with its copies, one taken
away among them).

| What the builder meets under the documents              | Whose     | What it does             |
| ------------------------------------------------------- | --------- | ------------------------ |
| a folder where it writes a file or takes one away       | sessions' | says it, passes it over  |
| a pipe or a device where a page or the record is read   | sessions' | says it, never waits     |
| a pipe, a link or no UTF-8 where it writes a file       | sessions' | writes over it           |
| a link, a folder or an unopened file at a copy's name   | sessions' | goes round it, or says   |
| a page whose copy's name would be too long              | sessions' | says it, keeps the strip |
| a link on a page's path that leads back to itself       | sessions' | says it, keeps the strip |
| a record or a page larger than its most                | sessions' | says it, never reads it  |
| a page its strip would take past its most               | sessions' | says it, keeps the page  |
| a page under what is no folder                          | sessions' | reads it as no page      |
| a page in a folder the account may not write or look in | sessions' | says it, keeps the strip |
| a record the account may not read                       | sessions' | says it, keeps the home  |
| a file the account may not write over or take away      | sessions' | says it, passes it over  |
| a copy taken away before it is moved into place         | sessions' | says it, passes it over  |
| a file where the documents' own folder is to be made    | sessions' | says it, writes nothing  |
| documents the account may not write, a file to change   | sessions' | says it, writes nothing  |
| the same documents, the home already as it would be     | nobody's  | ends well, touches none  |
| no room, a read-only mount, a spent quota, an I/O error | machine's | ends, saying the file    |
| no memory, too many open files, a file past its limit   | machine's | ends, saying the file    |
| any of those in a folder on another filesystem          | not known | says it, passes it over  |
| refused, where no mode or file there says why           | not known | says it, passes it over  |
| refused making the documents' own folder                | not known | says it, writes nothing  |
| any other fault met reading the record or a page        | not known | says it, passes it over  |
| any other fault, met making, moving or taking away      | not known | says it, passes it over  |

A
generation older than
the sixth kind, the proposal, fails its activation while a proposal's row
is recorded, since its builder has no word for the kind: roll forward to a
generation that has one, or take the row out of `sites.json` before
switching to the older one.
The system page
([`modules/system/site`][system]) is the first, and the mycelium map
([`modules/mycelium/site`][map]) is fed live by the node. Code
([`modules/repos/site`][code]) draws every repository live from the repos
daemon; where each repository and tree is home on it changes with the
disk, so the repos daemon writes its `homes.json` into the documents each
time a reading changes them, and a mount without its own `homes.json`
answers with the documents' one under its name. What each cell is for
and how far its plans have come, which a page of its own at `/forage/`
once drew, is said by the map's opened cell.
The disk's page
([`modules/disk-guard/site`][disk]), served at `/disk/`, accounts for every
gigabyte on a disk, fed by the disk-account daemon. It is declared on
every machine that imports the local sites, in [`disk.nix`][disk-nix],
as the network page is: one that imports them without the daemon's
module, which the workstation role brings to every account, or one whose
socket is gone, has the page all the same, and the page says the
daemon's socket isn't there.
The house's page ([`modules/net/home-site`][house]), served at `/home/`,
draws each thermostat and TV as itself with its controls and the line
that changes each, and each game console, on or away, with none, read
over the network page's feed from net. It is
declared in [`house.nix`][house-nix] as the disk's page is in its file.

The build also writes the strip every one of Joel's sites opens with,
straight after the page's skip link: the way home and that the page is an
app, nothing more, since the page's own line says how live it is. A page
carries no strip of its own; one that does fails its build. The home
writes the same strip into the documents it may change, so both read
alike. A page redrawn to the head that ends the bar across its top (the
kit's `quiet-head.css` says why; Code is the first, the machines' page the
next, the disk's the third, the network's
([`modules/net/site`][network]) the fourth and the mycelium map the fifth)
draws its own way home on its mark's line, and the build writes no strip
over it. On each of them minus, with nothing left to step out of, follows
that way home, and the home puts its cursor on the site come up from (the
kit's [README][kit] says how).

A live site can also be laid out as one folder that stands alone, for a
host that serves a folder as it is: `site.nix`'s `standalone` puts its
page at the root, copies the kit and the theme's web kit in beside it as
`kit/` and `web/`, points every page, style and import at them, and
leaves the strip out, since the home it leads to stays here, as it does
the way home a redrawn page draws in the strip's place. The two stay
apart, unlike the one `kit/` a document carries. Anything the folder
still loads from outside fails the build, naming the file and the
address, while a link to another of the sites stays as drawn. A page's
tags are read for that as a browser reads them, a letter at a time
([`tags.awk`][tags]), and each address as a browser's URL parser takes it
up ([`addresses.awk`][addresses]). Its feed is
still asked of `/feed/<name>`, so on a host that bridges none the page
says the sites' server can't be reached and keeps trying. On a host that
answers there, whatever answers is what the page draws, and where its
ways out lead, so a folder belongs only on a host whose feed the reader
trusts. How a folder reaches a host stays outside core.

A document takes its keys and its theme switch from the kit, loading
`/local-sites/kit/document.js` as a module rather than a copy of its own,
so every document learns what the kit does next. Its parts are the `.part`
sections, each opening with an h2, its list of keys the kit's card,
`#keys`, and its switch the look that card ends with. The home names, in what it says as it
builds, each document still loading a script file of its own.

| Path                                | What it holds                                           |
| ----------------------------------- | ------------------------------------------------------- |
| [`home.nix`][module]                | the server's unit, its options, the sites and the home  |
| [`disk.nix`][disk-nix]              | the disk's page: its mount, its row and its feed        |
| [`disk-fields.nix`][disk-fields]    | what that feed passes of a record, and what it holds    |
| [`house.nix`][house-nix]            | the house's page: its mount and its row                 |
| [`node-kinds.nix`][node-kinds]      | what the node's feed passes the map of each kind        |
| [`look-words.nix`][look-words]      | what a switch refuses in the launcher's words for a look |
| [`package.nix`][package]            | the server's build, its tests run as it builds          |
| [`rows-homes.nix`][rows-homes]      | what a switch refuses in the declared rows' homes       |
| [`site.nix`][site]                  | how the kit and a live site are built and tested        |
| [`kit.sh`][kit-build]               | the kit's build: typechecked, tested, its sheets bare   |
| [`standalone.sh`][standalone]       | a built live site laid out as a folder standing alone   |
| [`tags.awk`][tags]                  | the tags a browser makes of a page, for standalone.sh   |
| [`addresses.awk`][addresses]        | what those tags lead to and load, as a browser reads it |
| [`kept-comments.sh`][kept]          | what fails a script still holding a comment to stay     |
| [`headless-browsers.nix`][browsers] | the one browser a headless launch opens                 |
| [`src/`][src]                       | the server: config, door, files, gate, feeds, pages     |
| [`tests/`][tests]                   | the server run beside a stand-in daemon, and scripts'   |
| [`kit/`][kit]                       | what every live site shares: feeds, records, the switch |
| [`home/`][home]                     | the home's builder, its step at a switch and its styles |
| [`home/laying.py`][laying]          | how the builder lays a file, and whose fault one is     |

A live page's own test reads it in headless Chromium as Joel's browser
would, through the real server beside a stand-in for its daemon. What
every such test shares lives once in `tests/`: the stand-in
(`stand_in_daemon.py`, which keeps each steer and act on the house it is
asked and answers it as put, or refused in words a test sets) and the
server, the browser, a tab, the acting name with a browser proven on it,
and the web-design skill's page checks (`live_page.py`, loaded as a
pytest plugin for its `browser`), and what a test of a page's list of keys reads
the list by (`keys_sheet.py`). The system page's is `system-site-reads-live`, and the
map's `mycelium-site-reads-live`, which is built as five parts side by
side, each running every fifth case (`live_parts.py`), and passes only
where the parts ran each case the test holds once. `live-page-test.py` holds the budget
`live_page.py` keeps a page to, on a tab standing in for the browser's, as
`live-page-says-its-budget`, and `live-page-rests-test.py` the hold on what
a page shows at rest, with the list of rules each page still breaks, as
`live-page-holds-what-rests`. `heads.py` there reads every page's
markup alone, with no browser, holding each to the kit's head, or to the
head that replaces it where the page is named redrawn.

[addresses]: ./addresses.awk
[browsers]: ./headless-browsers.nix
[code]: ../repos/site
[disk]: ../disk-guard/site
[disk-fields]: ./disk-fields.nix
[disk-nix]: ./disk.nix
[daemons]: ../../docs/daemons.md
[map]: ../mycelium/site
[home]: ./home
[house]: ../net/home-site
[house-nix]: ./house.nix
[look-words]: ./look-words.nix
[kept]: ./kept-comments.sh
[kit-build]: ./kit.sh
[kit]: ./kit
[laying]: ./home/laying.py
[main]: ./src/main.rs
[module]: ./home.nix
[network]: ../net/site
[node-kinds]: ./node-kinds.nix
[package]: ./package.nix
[rows-homes]: ./rows-homes.nix
[site]: ./site.nix
[standalone]: ./standalone.sh
[src]: ./src
[system]: ../system/site
[tags]: ./tags.awk
[tests]: ./tests
