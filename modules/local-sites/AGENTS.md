# local-sites

The guide to the sites' server and the live sites on it, read before
changing either. What each file holds is in the [README][readme]; this
says how the pieces hold together and how to add a live page.

## The Platform

Every page Joel opens from this machine comes from one server,
`local-sites` ([`src/`][src]), on loopback at
`http://sites.localhost:8484/`. It serves three things:

- **Documents**: what sessions write into `~/.local/share/jitsusama/sites`.
  Each carries a copy of the web kit as a `kit/` of its own and takes its
  keys and theme switch from the shared kit's `document.js`. They're
  state, never a Nix value, and the home lists them from `sites.json`.
- **Live sites**: TypeScript on the [kit][kit], built by Nix with
  [`site.nix`][site]'s `localSite`, typechecked at its strictest, its tests
  run as it builds, and mounted at `/<name>/` from
  `jitsusama.local-sites.mounts`. Every live site reads the kit and the
  theme's web kit from the one copy at `/local-sites/`, so the browser
  fetches the fonts once for them all.
- **Feeds**: a WebSocket at `/feed/<feed>` the server bridges to one
  daemon's socket, as `jitsusama.local-sites.feeds` declares it, with the
  kinds and fields a page may read. The server is the daemon's client, as
  [`docs/daemons.md`][daemons] says, holding one watch for each kind of a
  feed that pages are reading and telling every tab from it. A watch no
  tab reads is let go when its daemon next answers, so a quiet daemon's
  stays open until then. A browser keeps a tab's feeds open for as long
  as the tab is, looked at or not, so a feed whose page asks nothing
  and is owed nothing wakes the server for nothing: its connection
  waits on its page and on the lines owed to it at once
  ([`src/turn.rs`][turn]). While a daemon gives no answer, every tab
  reading its watch is told `broken`, with the reason the last try ended
  for and since when the watch first broke, and the server tries again
  every two seconds ([`src/upstream.rs`][upstream]). A try that ends for
  another reason tells every tab again, the new reason since the same
  time; one that ends for the same reason tells nobody, so a page's line
  moves only when its words do; and a tab that joins is told the reason
  as it then stands, with what the watch holds before it only where its
  daemon has answered, since records told whole of a daemon that never
  said would read as its holding none. A reason that changes again
  within ten seconds of
  the last change told is held back, so a daemon failing two ways in
  turn moves the line at most that often, and is told once the ten
  seconds have passed if a try still ends for it. A daemon that answers
  and then fails, try after try, is shown live and broken in turn, which
  is what it is, each break since the first while it comes within ten
  seconds of the watch coming live, however long the daemon was away
  before it answered or takes to come back. A watch that stays live
  ten seconds has mended, and its next break is an outage of its own.
  A daemon can also hold a try for ever and end none, as a socket
  systemd holds does while its unit fails or hangs: one whose backlog is
  full takes no connection, and one that takes it may say nothing. Once
  a try has waited five seconds for either, every tab
  is told `broken`, with "the daemon's socket hasn't taken the
  connection" or "the daemon took the connection and hasn't answered",
  since the watch first broke, or since then where it hadn't. The try
  waits on, and the answer that comes at last brings `live`. Every
  watch's tries are timed on one clock, a thread made as the server
  starts ([`src/clock.rs`][clock]): a machine that can give it none
  fails the server's start, saying so, and no try makes a thread. A
  timer stopped while it rings stays stopped. A ring that panics is said
  once on standard error, as "local-sites dropped the timer of the watch
  of `<kind>` on the feed `<feed>`, whose ring panicked" and the
  panic's words, and that timer is dropped until the watch's next try
  sets it, while the clock times every other. Once it serves, the
  server still takes a thread for each connection, for each watch's
  follower and for each ask asked once (a get, a list, a health), and
  where the machine gives none it says so and ends nothing: the
  connection is answered 503, "the sites' server has no thread to
  answer on"; the watch's tabs are told `broken`, "the sites' server has
  no thread to follow the daemon on", and the clock asks again every two
  seconds while a tab reads it; the ask is answered `unavailable`, "the
  sites' server has no thread to ask the daemon on". An ask asked once
  waits on its thread for as long as its daemon's socket takes no
  connection, since nothing here can give a connect up, so sixteen may
  wait on one feed's daemon at a time and the next is answered
  `unavailable` at once, "too many asks already wait on the daemon". A
  feed may name another time than the five seconds, from half a second
  to two minutes, as `silent` in milliseconds beside its socket in
  `jitsusama.local-sites.feeds`. The server refuses a time outside those
  as it starts ([`src/config.rs`][config]) and the module as a machine
  is evaluated; core's feeds name none, since no daemon here has been
  timed past five seconds.

What holds it together:

- **Every page reads.** A feed passes reads (a watch, a list, a get,
  the daemon's health) and one ask of the server's own, `act`, and
  refuses the rest ([`src/gate.rs`][gate]). Records come trimmed to the
  kinds and fields declared, a field by its name at a record's top and
  whole, whatever the daemon tells inside it; health comes as the daemon
  gives it. The server answers only
  its own names on loopback, and opens a feed only to a request naming a
  page of its own as its origin. A browser can't forge that, but any
  process on this machine can. Any page here, documents included, can
  read every feed and send what it reads wherever it can reach. So a feed
  declares only kinds and fields fit for any page and any process here.
- **Only a page on the acting name acts.** Beside `sites.localhost` the
  server answers one acting name, `live.localhost`, on the same port.
  There it serves only what Nix built, each mount and what the sites
  share, and each feed: any other path, a document's or the home's, is
  sent to the same path on `sites.localhost`, so the way home still
  leads home, as is a mount's `homes.json` kept in the documents. So a
  page there shares its origin with nothing a session
  wrote. Each answer there says
  `Content-Security-Policy: frame-ancestors 'none'`, so no page elsewhere
  can lay one under a press. A page asks
  `{"id", "ask": "act", "act", "address"}`, `"text"` for a talk and
  `"want"`, `"value"`, `"raised"` for an answer, on
  its feed's own connection, and the gate refuses by the first of
  these that doesn't hold: the
  feed's handshake said the acting name's origin, which is
  `http://live.localhost:8484` ("only a page at" that "may act"); the feed names the act among its `acts`,
  each one of `pause`, `resume`, `wake`, `park`, `stop`, `close`,
  `talk` and `answer` ("this feed takes no act" where it names none);
  the browser is proven if a word is kept
  (`src/proof.rs`, "this browser isn't proven"); the
  address has
  an address's shape; and a talk has words, 64 KiB at most. The server
  writes the steer itself, from Joel
  ([`src/act.rs`][act]): the act and who asks, a park's time by its own
  clock, a talk's words under an id it mints, `talk-<milliseconds>`.
  An answer picks a choice, and is asked of the feed `agents`. It answers
  `{"id", "acted": {"act", "address", "machine"}}`, with that id as
  `talk` for a talk, or an error: `node-refused` with the node's why;
  `unsteered`, "never sent", where nothing left; `unanswered`, "sent, no
  answer, so it may have gone", where the node took the steer and gave
  no answer. The node has five seconds for both. While an
  act for a session waits, a second for it is refused, "already asked",
  and an act is one of the sixteen asks a daemon may keep waiting. The
  node's feed names eight; `hello` says which, and each asked is kept.
- **An act on the house is net's own ask.** A feed may also name
  `home`, which net's feed does for the home page: `{"id", "ask":
  "act", "act": "home", "do", "device"}`, with `"control"` and `"to"`
  for a `set`, `"key"` for a `press` and `"app"` for an `open` or a
  `close`. It is weighed by who asks and what the feed takes as any act
  is, and then each word must be a plain one, ASCII letters, digits and
  a few marks, refused by its field; an unlock, `set bolt unlocked`,
  passes only marked `"sure": true`, which the page says only at the
  second press of its sure step ([`src/house.rs`][house]). The server
  writes net's `{"ask": "home", ...}` from those words alone, the
  unlock unmarked, since net opens a door for a program of his own,
  which the server is, and refuses one from a session's command. It
  answers `{"id", "acted": {"act": "home", "device"}}`, or net's error
  in net's own code and words, or `unsteered` and `unanswered` as
  above. net has seventy-five seconds, since a thermostat's write and
  a TV's standby take many; one act per device waits at a time. A
  server that proves no browser takes no `home`, as it takes no talk
  and no answer.
- **What the acting name doesn't stop.** A browser can't say another
  page's origin, so no document and no page elsewhere acts through
  Joel's browser. Any process on this machine that reaches the port can
  say any origin, so an act is as open as the port is, to whatever here
  can connect to loopback.
- **The build writes the strip**, straight after a page's skip link, and
  refuses a page that carries its own, reads no theme from the shared
  copy, names a `kit/` of its own, or has other than one skip link
  ([`site.sh`][sitesh]). A page redrawn to the head that replaces the
  first, as Code and the mycelium map are, draws its own way home on its
  mark's line and is given no strip.
- **A file is answered by its tag.** The server sends an ETag with every
  file and answers a browser that already holds it with a 304, so a
  second visit sends no body again.
- **No script or sheet a site builds is sent with its comments.** The
  kit's tsconfig drops them from every site's TypeScript;
  [`site.sh`][sitesh] sends a script written by hand through the same
  compiler and each sheet through esbuild, unminified, so rules and
  declarations keep their order; the kit's `switch.css`, `head.css` and
  `quiet-head.css`, each ending with the card of keys, and the theme's
  `base.css` go the same way. A script
  or a sheet still holding a comment marked to stay fails its build, the
  kit's too
  ([`kept-comments.sh`][kept], [`bare-sheet.sh`][baresheet]). The
  comments stay in the tree. Still sent
  with theirs: `theme.css`, which the home reads as it is written, the
  home's own `strip.css` and `home.css`, which home.py copies, and the
  pages' few HTML comments, the strip's markers among them.
- **A live page with a reads-live test holds a budget**: today all five,
  the system page, the map, Code, the network and the disk's page. The
  test runs in headless Chromium through the real
  server beside a stand-in daemon. It holds a first visit to a number of
  files, kilobytes and elements, and a second to every file answered
  unchanged. A change worth more raises the budget in the same change.
  Every run's summary says what each first visit cost, passed or not,
  under the test it came from and in bytes beside its kilobytes, and a
  failure names each measure past its budget beside all three, and for
  elements, which tags grew. A file a first visit asks for twice fails it.
- **The map holds room instead**, since many changes grow it at once:
  its line is its measured cost when last set, written beside it, plus
  four files, 8 KB and 16 elements, so most changes never touch it. A
  change that grows the map says in its commit what it cost and why
  that's worth it. The figures come from the summary of a run that
  built the check, in the log of the one of its five parts that ran the
  first visit: one answered from the store prints nothing, and
  `nix log` keeps a built one's. A change that would pass the line sets
  it again to its measured cost plus the room, writing that cost beside
  it. Two changes that each fit can pass it together, since neither
  moves the line's file and a merge sees only files. So before merging,
  a change that grows the map runs the map's test again at its head
  over main whenever main's moves since its run change the check's
  derivation, which `nix build --dry-run` on `mycelium-site-reads-live`
  shows. The map's folder, all of `modules/local-sites/` and the theme's
  web kit build it today, which is an example rather than the list: what
  the check is built from moves as its inputs do, so the dry run decides
  whether a move of main's changed it, never this list. That run must
  come after main's last such move, or the change boards the train. If
  main still goes past, the change reverted for it did nothing wrong
  alone: it sets the line again from a run over main.

## Adding a Live Page

1. **Write it** two folders below `modules/`, as `modules/system/site/`
   or `modules/disk-guard/site/`, so its imports of
   `../../local-sites/kit/` resolve in the tree as they do in the build.
   It's served one folder deep, at `/<name>/` for the name it's mounted
   under, which needn't be its folder's, where the same address lands on
   the kit's mount. The site is flat: only its top-level `.html`, `.css`,
   `.svg`, `.md`, `.txt` and `.js` files, and the modules its TypeScript
   compiles to, are shipped. Give it:
   - an `index.html` whose head follows the system page's: the `theme-color`
     lines on `@dark-ground@` and `@light-ground@`, the script that
     restores the theme, `favicon.svg`, the web kit's font preloads, then
     `../local-sites/web/theme.css` (the build refuses a page without it),
     `base.css` and the kit's `head.css` before its own
     styles, and one skip link, its head built as the web-design skill's
     `sites.md` gives it;
   - a `favicon.svg` drawn in `@dark-tint@` and `@light-tint@`, which the
     build fills with its tint, as it fills the grounds;
   - its TypeScript on the kit's `feed.ts`, `records.ts` and `status.ts`,
     a `tsconfig.json` like the system page's, and any `tests/*.test.ts`.
     A command it offers to copy is built from feed data and goes into a
     shell, so quote every value in it.
2. **Declare it** in [`home.nix`][module]: its mount, as
   `sites.localSite { name; src; inherit webKit; tint; }`, where `tint` is
   the theme role its emphasis wears; the kinds and fields it reads under
   `jitsusama.local-sites.feeds`, in the daemon's feed if one is already
   declared, since a watch is shared only within one feed; and its row
   under `jitsusama.local-sites.rows`, which the home lists in place of any
   row `sites.json` has at its path. Put it behind what its daemon needs
   (the map behind a mycelium realm, Code behind repository roots), so a
   machine without the daemon neither mounts nor lists it. A page whose
   daemon a machine may lack, as the network page and the disk's are
   mounted wherever the sites are imported, says it isn't live and why,
   as the kit's `status.ts` words it, rather than failing, and where it
   draws nothing says in its own words what is missing, as the disk's
   says its daemon's socket isn't there: one that imports
   the sites without the daemon's module, which the workstation role
   brings to every account, or one whose socket is gone. Its feed asks at
   the socket its daemon's unit listens on, read from one file where
   the daemon's module keeps one, as the disk's reads
   `modules/disk-account/socket.nix`, never typed a second time.
   `home.nix` may not pass 800 lines, so a page whose declaration would
   take it there keeps its mount, row and feed in a file of its own that
   `home.nix` imports, as the disk's does in [`disk.nix`][disk].
3. **Prove it** in [`checks.nix`][checks]: `<page>-site-holds`, named for
   the page rather than its mount, the site built on plain looks, and, in
   [`live-checks.nix`][live-checks], a reads-live test kept in the site's
   own `tests/`, on [`tests/live_page.py`][livepage] beside a stand-in for
   its daemon. Pass
   it the feed's declared kinds, as the map passes `NODE_KINDS`,
   so the server trims as it will here and a field the feed drops fails
   the test; the system page's test still writes its own and isn't the
   one to copy for this. It holds the web-design skill's page checks and
   a `Budget` set a little above what the page costs now. Name each check
   in `check-descriptions/`. Every top-level `.html` a site serves is
   a live page Joel opens, wearing the family head; a page that isn't one
   stays out of the site's folder. Add its `index.html` to `pages` in
   [`heads.nix`][heads], which `heads-are-the-kits` holds to the kit's
   head, or, once it is named in `redrawn` there, to the head that
   replaces it: the mark's line with the way home and the keys, the
   title, one sentence, and at the foot the page's one status, with its
   list of keys written `<div class="keylist" id="keys" popover>`, its
   keys and nothing else, which the kit draws as its card (the kit's
   README says how). A page is
   named there in the change that redraws it, which takes it off
   `AT_REST_STILL` in `live_page.py` too. The gate fails while a page core
   mounts on the realm workstation in
   [`checks.nix`][checks] goes unnamed, saying which in its build's log.
   A mount behind an option that workstation doesn't turn on isn't seen,
   so turn the option on there too. Build the site with `localSite` from a
   path in the tree, and write its skip link alone on a line of its own,
   from its `<a` to its `</a>`, before the head. A new
   page opens with the head: the check fails on a name that joins
   `waitingForTheHead`, and a page that moves to it leaves that list.

A live site can also leave this machine as one folder that stands alone:
`site.nix`'s `standalone`. It refuses a folder whose pages, styles or
modules still load from outside it, by what it can read, and its header
says what it can't: an address handed to fetch by a name, as Code reads
its rows, is one. It takes the strip out, and the way home a redrawn page
draws in its place, since both lead out of the folder, and refuses a page
that still links to the sites' home under any name: a link whose address
comes to the sites' home, the folder above where a site is served, or its
index.html, however the page writes it of dots, slashes, a query or a
fragment, from the root or by a climb past it, so a folder served alone
at a host's root writes its own page `./`, never `/`, as the refusal
says. A link to another of
the sites stays, as the ways out a module draws do. A page's tags are
read by `tags.awk`, which walks the page a letter at a time as the HTML
standard's tokenizer does, and their addresses made ready by
`addresses.awk` as a browser's URL parser makes them. Neither reads
markup by a pattern, since the longest match makes one tag of two, and a
case for either goes in the tables of
`tests/a-live-site-stands-alone-as-a-folder.sh`. The page still asks
its feeds at `/feed/` on the host it's served from, and draws what answers
there, where its ways out lead among it, so a folder belongs only on a
host whose feed the reader trusts. Deploying it stays outside core.

[act]: ./src/act.rs
[baresheet]: ../theme/web/bare-sheet.sh
[checks]: ./checks.nix
[clock]: ./src/clock.rs
[config]: ./src/config.rs
[daemons]: ../../docs/daemons.md
[disk]: ./disk.nix
[gate]: ./src/gate.rs
[heads]: ./heads.nix
[house]: ./src/house.rs
[kept]: ./kept-comments.sh
[kit]: ./kit
[live-checks]: ./live-checks.nix
[livepage]: ./tests/live_page.py
[module]: ./home.nix
[readme]: ./README.md
[site]: ./site.nix
[sitesh]: ./site.sh
[src]: ./src
[turn]: ./src/turn.rs
[upstream]: ./src/upstream.rs
