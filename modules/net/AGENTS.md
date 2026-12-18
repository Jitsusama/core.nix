# net

The whole home network, read from this machine: every device on it, the
roles each plays, and the links between them. A Rust program, `net`,
keeps one record of it and draws it for Joel. His bar (2026-11-14):
"i want fully nerdiness for switch and modem details, at least to the
level of detail for eero", in generic words that fit any device, "i
never want to lose details just to make them fit into a box", and maps
derived from what's read.

## The Words

A device is one box, and its roles are what it does: modem, router,
access point, switch, receiver, printer, television, thermostat, game
console or client (docs/glossary.md's Network words); not console, which
the glossary keeps for the text screen. One eero is one device with the
router and access point roles, listed once. Each vendor is a source
behind those roles: eero's record (the eero daemon's), the cable modem's
status pages, the switch's web page, a Sony receiver's UPnP answers, an
HP printer's status pages, an Apple TV's AirPlay answer, a Samsung
TV's own page and a paired HomeKit accessory's own answers. No
vendor's command reads another vendor's equipment, so the modem, the
switch, the receiver, the printer, the Apple TV, the TV and the
thermostat are net's alone, and `eero` keeps only what's eero's.

## The Record

[`tests/network.json`][record] is the home network as one record,
`net.network/1`, the shape the daemon writes to
`$XDG_RUNTIME_DIR/net/network.json` and every view reads:

- `collected_at`, and each source's `read_at` and `since`: seconds since
  the epoch, so a reading's age is one subtraction.
- `sources`: each source, whether it's answering, unreachable or signed
  out, and why. A source reads only the minute it's in, so the daemon
  carries each over from the last minute that named it. One still not
  answering in the same way keeps when that began, if that minute was in
  the last five, so no outage carries across a suspend longer than that;
  eero's says when its own state began, from eero's record, and the
  switch's from its reader's, so each keeps that. One that
  didn't answer keeps when it last did, however long ago, since that
  stays true while net isn't looking. So a minute eero doesn't answer,
  naming none of its devices, loses nothing. A daemon starting carries
  over the sources the record it finds names, when that's net's schema.
  A switch not answering is `carrying` while eero says every cable
  behind the gateway, and every wired node's cable back, is linked at its
  port's best speed: it still forwards, so the health word says it
  quietly rather than as an outage. One cable dropped or slowed ends it.
  The field is left out while false.
- `devices`: each device's generic fields, its ports and radios, a
  role's own block (a modem's channels and log, a receiver's volume and
  what it's doing, a printer's ink and what it's doing, a television's
  power, a thermostat's temperature, humidity, what it's doing, mode,
  set points and room sensors, with whether it answered and when it
  was read), a client's `speed`
  each way as eero counts it, now and at its busiest in eero's last hour
  with when, and `detail`, every
  field each source gives about it in the source's own words.
- `links`: a cable or a radio link, port to port or radio to radio; the
  map is drawn from these.
- `internet`: the internet beyond the modem, its provider and speed each
  way from eero's last speed test, which runs from the gateway and so
  measures the internet alone; and `carried`, what the line carried over
  the last day as eero counted it at the gateway, the bytes each way and
  each hour's average speed, so an hour reads against the line's own.
- Each device's `path` and the record's `concerns`, worked out rather
  than read (`src/room.rs`). A path lists the devices to the modem and,
  each way, its chokepoint: the hop with least room, a cable's speed or a
  radio link's less the time its busier radio is busy, or the internet. A hop
  with no figure (eero gives Wi-Fi backhaul only as bars) is counted in
  `unmeasured`, never guessed. A concern is a radio busy 50% or more (the
  map's gold), a Wi-Fi link at -70 dBm or weaker, a cable under a gigabit,
  the internet as a chokepoint, said once each way, a modem channel that
  lost 100 or more it couldn't repair and ten times any other's, unless
  the day shows it lost none lately, or a
  device using 80% or more of the internet's speed one way, which fills
  it for every other. A switch whose reader says it heard its pages
  unanswered for an hour, with the modem answering, is one too,
  `unanswered`, its device `switch`, saying how long and that turning it
  off and on at its plug mends it, or where eero lists its hardware
  address instead (The Switch's Reader). They're
  listed worst first, by how far each kind reaches: the channel's
  losses, a device filling the line, a silent switch, a slow cable, a
  busy radio, a weak link, then the internet.
- What the day says, from net's own readings (`src/history.rs`): each
  radio's `busiest_pct` and `busiest_at`, and the modem's `lately_s` with
  each downstream channel's `lost_lately`, counted from the earliest
  reading since the modem last started and only once that reaches back an
  hour. The busy and lost concerns say them when they're known. And each
  thermostat's `day` (`src/thermostat_day.rs`), once the day holds a
  reading of it before this minute: `over_s`, how far back its readings
  reach; `temperature_c` and `humidity`, each its `low` and `high` with
  `low_at` and `high_at`, the first time it read so, this minute's
  reading included; `heating_s` and `cooling_s`; and `settings`, each mode
  with only the set points that mode holds to and its `held_s`, longest
  first. A reading counts until the next, two minutes at most, so time
  net didn't see, as across a suspend, isn't counted. Only a minute it
  answered is kept, so a silent thermostat's day ends at its last answer.

A figure keeps its unit in its key (`speed_mbps`, `power_dbmv`, `up_s`),
and one a source doesn't give is `null`, never a guess. The day's figures
are left out until net has readings for them, so a record without a day
reads as it did before them. `src/model.rs`
holds the types, and its tests hold the record to them both ways.

## The Daemon

`net daemon`, the user service `net` in background.slice, reads
each source once a minute and writes the record whole, through
`network.json.new` and a rename, so a view never reads half of one.
It serves the record on `$XDG_RUNTIME_DIR/daemons/net.sock`, which
systemd holds for it, in the daemon interface every daemon speaks
([docs/daemons.md][daemons]), through daemon-serve. Each round hands
daemon-serve the record split by kind ([`src/serve.rs`][serve]), so a
watch is told only what moved:

- `device:<id>`: a device whole, its roles, radios, ports, speed and path.
- `link:<a>|<b>`, its ends sorted: a link whole, with `crossings`, how
  many devices' routes to the internet cross it. It counts routes, not
  traffic, since eero gives no figure for what a link carries.
- `source:<name>`: how each vendor's source stands, with its reason.
- `internet`: the one record of the internet beyond the modem.
- `concern:<concern>:<device>[:<on>][:<other>]`: what's worth a look, its
  own kind as `concern`, since `kind` is the record's, and its `rank`, its
  place worst first from 0, since a watch hears records in key order.
- `away:<id>`: a game console off the network, as the record's `offline`
  keeps it, with `since`, when it was last on, so a watch sees a console
  put away leave as a device and come back as away.
- `uplink`: who fills this machine's own upload, served only while it's
  watched, and only on Linux ([The Uplink](#the-uplink)).

The record's `collected_at` isn't served: a device and a source carry
their own `read_at`, and the internet its `measured_at`. Health says each
source's state, with its reason when it isn't answering.
Each minute it also appends the figures that swing, each channel's losses,
each radio's busy share and what each thermostat that answered read and
was set to, to `$XDG_STATE_HOME/net/day.jsonl`, and
reads the last day of them back before writing the record. The file is
trimmed to the day about once an hour, through `day.jsonl.new` and a
rename, and a line that doesn't parse is skipped, so a crash costs a
minute. It survives a restart, and a file that can't be kept costs only
what net says of the day.

A file net, eero or the switch's reader can't write, as on a full disk,
costs only that file: each keeps going from memory and says so in its
journal once a spell, again when the cause changes, and again when it's
kept (`src/record.rs`). A whole write removes its partial; the minute's
figures are appended to the day file, and only its hourly trim is written
whole. net's own folders cleared away are made again, its state folder
by the next minute's figures; eero's isn't, since
its socket lives there and only a start binds it, so eero stops for
systemd to start it. So a file left stale is soon taken as stopped, net
judges eero's record by how long its `read` has stood, past 15 minutes,
three of the daemon's slowest reads, and the switch's report by how long
it has stood since net saw it change, past 5 minutes, each counted while
the machine was awake (`src/awake.rs`), since both daemons pace their
reads on a clock a suspend stops. Either then reads as unreachable, naming
the service to look at, and eero's devices stay as last read.

Every box net and the switch's reader ask is on the home network, so
none is asked through a proxy, whatever `HTTP_PROXY` and the like name:
each ureq agent begins at `sources::unproxied`, and a test fails on a
line elsewhere in net, comments on a line of their own aside, that
begins an agent, called or handed on, names a proxy, or names ureq
otherwise than each by its own path to a type at its root, an error or
`http`, never in a group at ureq's root, or that reads Rust but from a
`.rs` file beside it. A second test holds net's manifest to taking ureq
by its own name, on `LINE` with only its version free, so with
`default-features = false` and no features, as ureq's `socks-proxy`
brings no dependency the lock would show, and with no escape or
multi-line string anywhere in it, comments included. A third
holds its lock to net alone taking ureq, from crates.io, as the release,
checksum and dependencies `READ` and its neighbours name, the ones the
scan's lists were read against, and to none of the HTTP clients it
lists. The scan can't see ureq's default settings reached by
inference alone, as `Default::default()` typed by the line before, nor
a macro a crate beside net exports; the lock test can't see a client
its list doesn't name; and none sees a feature turned on from outside
the manifest, as by `buildFeatures` in `package.nix`, a target the
manifest builds from a file outside `src`, or a line led by `//` that
a string or block comment opened before makes code. A proxy would answer in the box's place,
while the checks judged the box at the address: the switch's status
pages, and the TV's proof, its apps and an act sent to one. The
switch's password, the TV's remote and HomeKit go over sockets net
opens itself, which never took a proxy.

- eero: the eero daemon's record, `$XDG_RUNTIME_DIR/eero/home-network.json`,
  never eero's cloud, which keeps one reader. `src/sources/eero.rs` maps
  each node and device; its whole entry stays as `detail.eero`.
- The modem: nine status pages at `http://192.168.100.1/data/<page>.asp`,
  read without signing in, one at a time with a two-second limit.
  `src/sources/modem.rs` maps them, and every page's answer stays as
  `detail.modem`. Its log's times are placed by the modem's own clock
  against ours, rounded to 15 minutes, and `clock` keeps what it wrote.
- The switch: its reader's report, `/run/net-switch/report.json`
  (`net.switch/1`), never the switch itself (below). `src/sources/switch.rs`
  maps it into one device with the switch role, which stands for the box
  where eero lists it as a wired client by the same hardware address; the
  report's status stays whole as `detail.switch`. When one port alone is
  linked, eero's cable to the switch comes in on it.
- A Sony receiver: each device eero lists with Sony as its maker and
  audio as its kind, at the address eero gives. It asks its UPnP
  description at `:8080/description.xml`, then, posted to the services
  the description names, `GetVolume`, `GetMute`, `GetTransportInfo`,
  `GetMediaInfo` and `GetPositionInfo`, then its rendering service's
  description for its volume's scale, then Sony's action list and
  `getSystemInformation` from it: nine reads, one at a time, two seconds
  each. A URL an answer names is asked only when it's on the receiver's
  own address, and no redirect is followed, so no answer can send a
  request outside the home. `src/sources/sony.rs` puts its volume and
  what it's doing, in plain words, on eero's device for it, now a
  receiver, and every answer stays as
  `detail.sony`, read from XML by `src/xml.rs`. Registering as its
  remote, sending it a key or text, or setting its volume waits on
  Joel's yes, so none is asked.
- An HP printer: each device eero lists with HP or Hewlett as its
  maker and printer as its kind, at the address eero gives. It asks four
  fixed LEDM pages under `/DevMgmt/`, `ProductStatusDyn`,
  `ConsumableConfigDyn`, `ProductConfigDyn` and `ProductUsageDyn`, one at
  a time, two seconds each, following no redirect and nothing an answer
  names. `src/sources/hp.rs` puts what it's doing, its ink and the pages
  it has printed on eero's device for it, now a printer, with its model,
  firmware and serial, and every page stays whole as `detail.hp`.
  Printing, scanning, changing a setting or clearing an alert waits on
  Joel's yes, so none is asked.
- An Apple TV: each device eero lists with Apple as its maker and
  media streamer as its kind, at the address eero gives. It asks
  `:7000/info` once, two seconds at most, following no redirect: what
  the AirPlay receiver says of itself to anyone, as a binary property
  list. `src/sources/airplay.rs` gives eero's device for it its model by
  the name Apple sells it under (`AppleTV6,2` is an Apple TV 4K, 1st
  generation) and its build as firmware; it stays a client, since no
  role names a box that plays to a screen. The answer stays as
  `detail.airplay`, but for the keys it pairs with and the address it
  was asked from. What it's playing and its volume are said only to a
  paired device (HomeKit Accessories).
- A Samsung TV: each device eero lists with Samsung as its maker and
  generic or media streamer as its kind, at the address eero gives, so
  a box eero places as a phone, tablet or computer isn't asked. A box
  that has answered as a TV is asked at the address eero lists it on,
  whatever maker or kind eero gives it later, since its own answer said
  it was a TV; one eero lists on without an address can't be asked, so
  it keeps its name and says it isn't answering as a TV. It asks
  `:8001/api/v2/` once, two seconds and 64 KB at most, following no
  redirect: what the TV says of itself to anyone, as JSON. Only an
  answer saying `Samsung SmartTV` counts; any other box says nothing,
  answering or not. `src/sources/samsung.rs` makes eero's device for it
  a television, with its model, whether it's on or in standby, and the
  name it was given on its own screen, which stands for eero's unless
  Joel nicknamed it there. A TV that answers on is asked which app is
  on its screen, by the same pages `apps` reads (below), only where its
  answer's `wifiMac` is the hardware address eero lists it by and it
  was asked at an IPv4 address, so a box at its address on another
  network, or one given its address since, is asked nothing; a cabled
  TV that says only its Wi-Fi address isn't looked at. Those on screen
  or running at the last look go first, so a minute showing the same
  app costs an ask or two once nothing is held. Such a look makes, in
  what's left of it, the asks a sweep cut short left, which after a
  first sweep cut short can be a hundred or more, until each answers;
  it asks nothing else. One it makes that fails, or doesn't reach in
  time, stays held and is made again the next minute, and its failures
  don't stop the rest, since the TV has just answered the app on its
  screen; one the TV says it hasn't leaves its apps until the hour's
  look. The first look after it wakes and the
  sixtieth look since, whatever is on its screen, ask after every app
  net knows, which says the
  apps it has, as do the 1st, 2nd, 4th, 8th, 16th and 32nd looks since
  it first says it has none, or while it owns to none and holds only
  asks a sweep left to make again, so a TV that owns to its apps only
  once awake is found within minutes and one that never does costs seven
  sweeps an hour, the hourly one among them; a doubling sweep that
  finds apps and hears of every one starts the hour over, as does a
  list of apps it owned to coming back empty, but not asks a sweep left
  to make again answered later; a doubling sweep of one holding asks to
  make again asks those first in time, so a TV still slow carries the
  cut-short sweep on, and while it finds no app holds none of the rest
  it leaves unasked, since it said it hasn't those, so a sweep needing
  three looks asks each app once. One that finds an app holds them all
  and asks them again the next minute, since the TV, awake now, may
  have said it hasn't them just as it woke; an ask that failed is held
  whatever it finds, and what it keeps stays in the TV's own order. A
  failed
  look at a TV keeping apps as its own, or asks a sweep left to make
  again, counts toward the hour, so one that says nothing of those few
  is swept whole within it; a failed look at a doubling sweep of one
  owning to none isn't counted, since that count is when it's next
  swept, so one whose sweeps keep failing is swept each minute until
  one answers, at most a second or two of asks, as a TV never looked
  at is. Each look between asks
  after only those not answered already,
  so a minute on an input costs one ask an app it has, and an app
  installed while it stays on is found within the hour. A look asks
  four at a time, in the order it holds them, each of four shares
  taking every fourth, and starts no ask past five seconds, its two rounds
  of asks sharing them; once every one of a round's four has failed
  with nothing answered, as a TV in standby answers nothing, that
  round asks no more, so a silent TV costs each round a second's wait,
  or two where it asks more than four apps, since shares failing
  together each start one more ask: a look of about one to four
  seconds. A 404 says it hasn't the app, as does a whole app's
  page (its id, name and how it stands) naming another app or a name
  net won't say, which the TV gives again at every ask: an ask refused
  by another status, cut short, unread, answered with what isn't a
  whole app's page or not reached in time leaves the app among those
  it has, asked again in the same look's second round and at the
  next, so a sweep cut short carries on; an app asked again is said
  by its second answer alone. The look
  fails, rather than reading as an input, only where the TV said
  nothing of any app asked after in either round. Its block then
  carries `app`, the app's id and name; none while it shows an input or
  its home screen, while it's silent or in standby, in a round met as
  away (below), or in a minute its look failed,
  which keeps the last look for the next and is said once a cause; its
  `apps` stay those the last look answered as apps through five failed
  looks in a row, each minute read as an input, each app offered
  alone; from the sixth, said once, none, and the Apps row says not
  known yet. A TV
  heard once is remembered, in `$XDG_STATE_HOME/net/televisions.json`
  across restarts, written when a TV says something new or the file
  holds an entry that isn't a TV's answer, which is said once by the
  addresses dropped; no file is made while none is heard, and one that
  won't read or that a later net kept in another shape is said and
  left only until a TV is heard, when this net's map is written over
  it (a later net's still a map of strings is taken for this net's,
  and what this net refuses in it is dropped at once), and only
  where its answer gives eero's hardware address for it, so a stranger
  at its address is never kept in its place (a cabled TV saying only
  its Wi-Fi address is then not remembered while it's silent): a minute
  it's silent, or answers as something else, keeps its name, role and
  model and says it isn't answering as a TV, in net's words, never the
  box's. So does a minute a TV answers there by another's hardware
  address or none, said apart with the way back, so a stranger can't
  rename it even for the minute; that makes the source unreachable
  while no other TV answers as itself. While the last record took this
  machine as away (at its start, the record a daemon before it left,
  as far as its sources carry an outage: five minutes, past a restart
  after a failed round), or while two rounds running have heard
  neither the modem nor a new report from the switch, or none has in
  the last three
  minutes by the wall clock, as at a boot away before any record says
  so or a lid closed at home five minutes or more opened elsewhere, such
  a page is refused
  whether the TV was heard as itself or not, said as met away, so a
  cabled TV is taken as it answers only at home, and nothing such a
  round hears is kept. The journal says once each time rounds turn to
  meeting TVs as away, with which of those held, and back. The switch
  is heard only from a report of its schema stamped in the last five
  minutes, its reader stamping a round as it begins, so one left in
  /run before a longer suspend says nothing, and only where its stamp
  has moved since the last report a round took, so one standing
  unchanged counts as a miss; a start takes its record's hearing of
  the switch by the report's own stamp the same way, and a first round
  finding that same stamp takes nothing from it. One missed modem read
  after a round heard home is a hiccup and stays home, through up to
  two minutes of reads, so a home whose switch doesn't answer keeps
  its TVs; a round met away costs every screen's app and memory and a
  cabled TV for the round, so at home it comes only after two rounds
  hearing neither, or a first round after a wake, or after a start
  whose record heard neither in the last three minutes, that misses
  the modem. A move to another network, or a wake elsewhere from a lid
  shut under five minutes, is met as home for two rounds at most while
  one daemon runs (each restart between takes its record's hearing
  again, so holds one more round for each, while within five minutes
  of the report's stamp): a report the switch's reader wrote
  after the last round at home is heard once, and the round after it
  is a hiccup; a reader slower than two rounds while the modem is down
  costs a round met away, said as no new report heard. Away is judged by
  the modem and the switch,
  so a network elsewhere that answers JSON at the modem's address
  reads as home. A record dated ahead of the clock says nothing at the
  start, as it carries nothing. The commands judge by the record alone,
  so in a boot away's first minutes, and for the few after a wake
  elsewhere until the record's sources say both unheard, `press` and
  `apps` still take the TV's address as home, a first press trusting
  whatever answers there.
  The address is the answer's own word for itself, so this stops a
  bystander, not a box that copies the TV's address, which is kept as
  the TV for as long as it answers. A TV
  asleep stays on eero's list but goes silent, so silence leaves the
  source answering, with the time it last answered, across a suspend
  too; a daemon starting while every TV sleeps names the source, with
  no time read, only for a TV a daemon before it heard. Only an answer that isn't a
  TV's (another page, an error status, a redirect or a page past 64 KB),
  while no TV answers as one, makes it unreachable. A TV switched off
  leaves eero's list of devices on, so it isn't asked; it's forgotten
  only once eero knows it neither on nor off. A minute net can't read
  eero's record (it's missing, can't be opened or doesn't parse), or
  one listing no devices, asks no TV and forgets none. The answer stays as
  `detail.samsung`, but for its ids and the addresses eero gives. The
  daemon only reads it: keys are pressed by the command, below.
- The `homekit` source: each HomeKit accessory paired with this machine
  (below), and only those, so a house with none paired names no such
  source. Each minute the daemon asks each one eero lists on, at the
  address eero gives, over a session its pairing verifies afresh, and
  reads `/accessories` (`src/homekit/heard.rs`), each step held to 2 s
  as a modem page is. The deadline of an answer, 6 s, is checked before
  each read inside a frame as between them, so an answer ends within
  8 s; a round's read of one thermostat is three answers after a 2 s
  ask and a 2 s connection, so one that trickles can hold the round
  about 28 s, inside the minute. The pairing is opened once while its
  file stays as it was, whatever the accessory answers, so the minute
  doesn't start systemd-creds, and again once the file changes, as
  pairing anew changes it. One whose file won't open as a pairing
  isn't tried again until the file changes either. A minute eero's record
  lists no devices, or an empty list, asks none and forgets none.
  `src/sources/homekit.rs` makes eero's
  device for it a thermostat, its figures in °C whatever its screen
  shows. One heard once keeps its last reading while it's silent, or
  while eero stops listing it, said as not answering with when it was
  read, until its pairing is gone. A thermostat never sleeps, so the
  source is unreachable while none answers, saying why. The daemon only
  reads it: a set point is changed by the command, below.

It listens on nothing and asks nothing outside the home network. Away
from home the modem doesn't answer, and the record says so while eero's
devices stay.

## Home

Joel, 15 Dec 2026: "most of these devices it makes no sense to have
controls via our network interface, we need to have some concept of home
like we do for desktop/machine/network that gives access to this shit and
controls tailored for each device, though of course, they should also be
cross-linked with the rest." So what is done to a device in the house is
Home's, `src/home/`, and the network keeps links, addresses and traffic.
net answers as `home` too, a link the package lays beside it, and as
`net home`, where the network's help leads to it; `SKILL.md` teaches it
to pi. `home` typed bare, or `home devices`, lists each device in the
record, as `net status` shows the network; `home devices NAME` shows
one, its controls first, then what it says now, then a thermostat's
`day`, then its entry on the network (`net devices NAME`), whose page
ends with the line back to its place;
their answers carry the same lines, `network` in a place and `home` in
`net.device/1`, null for a device only on the network. Each line names
the device by its name only where that name finds it again and no
other and draws as written. One two devices share, one spelling an id
or address in any case or reading as one (`mac:`, `eero:`, an IP or
hardware address), opening with a hyphen or with a space at an end,
holding anything but printable ASCII, accented Latin, CJK, kana or
Hangul (a control, a blank, a look-alike such as Cyrillic o), or past
32 cells quoted, is named by its id (`views::naming`), an address only
where another bears its id too. An id or IP address two bear is
refused, each said by name and address. A shared name's refusal lists
each one's id, and a mistyped name nearest one several share offers
that name. Each act is a leaf under it: `mode`, `heat`,
`cool` and `read` for a thermostat, `press`, `apps`, `wake` and, of an Apple
TV, `read` for a TV,
`pair` and `forget` for any HomeKit accessory, `lock`, `unlock`, `set`, `code`
and `read [history]` for a lock. A setting typed with no
value is told so with the line holding one, before the record is read;
one too many the kit refuses. The acts once typed after `net devices
NAME` are still taken there and handed to Home as typed, `thermostat`
as Home's own setting words or a read, so old lines work; any
other word after a name is one too many. Each control is declared
rather than drawn by hand, `home::Control`: a choice with its words, a
number with its least, most, step and unit, keys pressed rather than
set, which stand nowhere, or apps opened and closed, and where each
stands now, so the launcher
and the page draw it alike from `net.home/1` and `net.home-device/1`.
A thermostat declares its mode and two set points; a TV its power, on
or standby, as it says it while answering, its apps, and its volume,
remote and input keys, each a word `press` takes. Its apps are those it
answered as an app at a look, named from `src/television/apps.txt`,
with the one on its screen; never an ask a slow or refusing TV left to
make again, which a sweep cut short holds. One it answered leaves them
once an ask of it is refused by a 4xx not meaning later, or answered
with what isn't an app's page, and at the hourly look once its ask fails at all;
it's asked again, and back the look it answers. A set point's bounds are what
net takes, 5 to 35°C, not yet the accessory's own. A game console, a
device whose role is `game-console`, declares no control yet: it's on
while it's among the record's devices, and away while it's among its
`offline`, where `home::away` finds it, listed after those on the
network with `away` true, `last_on` when its source last saw it (an RFC
3339 time or null), its maker and model as its figures and a null
`network`, since the network holds no entry for one away. eero's fold
leaves out one an eero device holds by its id, or by the hardware
address its id names, in any case, and says one listed twice once, at
its later time; Home and the home page leave out one any device holds;
a dock's address holds nothing. `home devices NAME` of one away is refused
as `net devices NAME` is, saying when it was last on.

The daemon serves the house to the launcher's Home place as ready rows
(`src/home/rows.rs`, ../ready-rows), records of the kind `row` in the
place `home`, which a watch names to hear: a row for each device, saying
what it does and is set to, its figures in its drawer, a thermostat's
past day among them (its ranges, heating, cooling and each setting held
for a minute or more, though not when each low and high came), and when
it was
read as a time the shell words; inside it a row for each control; and
inside each control a row for each value, a set point's every half
degree three degrees either side of where it stands; and inside a TV a
row for each key its rows press, its volume up and down, play and
pause, the rest of its remote waiting for a surface of the launcher's
own, since a row moves the launcher's cursor, not the TV's. Inside its
Apps row, which says what's on screen, or that it isn't answering, or
that its apps aren't known yet, is a row for each app while it answers:
Return asks `{ "ask": "home", "do": "open", "device", "app" }` by the
app's id, run as `home devices ID apps open APP`, and the one on screen
is chosen and offers `close` as its second act, never Return. A value
says whose it is, its device and control, as its note, and a key its
device alone, since no row of its control's stands to name. Each
value's act asks `{ "ask": "home", "do": "set", "device", "control",
"to" }`, with the control's row as it will stand, so the launcher draws
the change at once and puts it back if refused; a key's asks `{ "ask":
"home", "do": "press", "device", "key" }`. The daemon answers each on a
thread of its own (`src/home/act.rs`), finding the device in the house
it serves now: a thermostat set through its pairing as `home devices
NAME heat 21` does, and a TV's key or app act run as that very line,
`home devices ID press KEY` or `apps open APP`, through Home's own
commands with no terminal, so the row does what the command does. One
device's acts are made one at a time, each starting from the house as
the act before it left it. A TV's power set takes the step
`home devices ID power` takes, which asks the TV now and presses its
power key only while it says it's on, since the key turns it either way,
then reads it until it stops saying so, under a turn per TV; what the
record says decides nothing. The daemon keeps what the step came to
itself and journals its line, `net: home: ID: LINE`, so a standby that pressed
nothing is told as one. A
TV that a power set was heard by, or whose page said it's in standby,
is served as set and said to answer; one sent a wake with no address to
hear it at keeps all the round said, its power too, and one whose page
went unanswered when a standby asked, so nothing was pressed, is served
as not answering with no power or app, rather than as the round had it,
so its row doesn't go back to on once the launcher stops holding what it
drew. What a done act changed is served before it's answered
(`Served::mended`): a thermostat as it read just
after the write, with the day the round worked out, kept over any round's reading taken before it or in its
second, answering as each such round found it, kept through a round that
lists no such device, as one that couldn't read eero's record lists none
and one where eero lists the thermostat off the network, given up once
a round lists the device with no thermostat; a thermostat's act ending
while the house lists no such device is kept for the next round listing
it, and one that ends on a device listed with no thermostat serves
nothing, though answered done; and a TV's power as set or an app opened or
closed, made to the TV as served when the act ends rather than as the
act found it, so a round served while the act ran keeps what it read,
and a TV a round no longer holds isn't put back. Without that the
launcher, which holds the row drawn as it will stand for five seconds,
would put a change that worked back until the next minute's round. Each
answers `done` or an error whose `said` the row shows, with why where
there is one, coded by how it failed: `refused`, `bad-ask`, `no-device`,
`unavailable`, `try-again`, `no-record` or `failed`. Every word is the
launcher's, from the words file `net daemon --words` is handed
(`launcher/words/home.json`); without one, or with one holding none of
Home's things, it serves no rows and takes no act, so its socket is
read-only. Its tests read net's slice of it, `tests/words.json`, which
`the-daemons-test-the-launchers-words` holds to the launcher's own.

The socket lends the house's pairings to whatever reaches it. A session
pi fences reaches it only where the machine lets net's socket through;
there a typed act asks it as a row does (`src/home/through.rs`,
`net.asked/1`), any remote key but power. The
sites' gate (../local-sites/src/gate.rs) passes a page only `hello`,
`watch`, `unwatch`, `list`, `get`, `health` and `act`, never `home`. Any
program of his account reaches it as `home` does, so every act is told.

Every act is told to a journal with who asked it and how it ended
(`src/home/told.rs`), since any program his account runs can set the
heat, press the TV's keys, wake it or forget a pairing. A row's ask, or
anything else on the daemon's socket, is a line of the daemon's,
`net: home: set heat to 21 asked of ID by PROGRAM (process N), the
person's own: done`, naming the process the kernel says asked
(../who-asked) and, where a pi session's command asked, the mark it
carries. An act typed is an entry under the name `home`, read with
`journalctl -t home`, naming the process that started `home`, with its
device, process, session mark and end as fields of their own. The daemon
runs a row's act through Home's commands untold, so an act is told once.
A session's command is told, not refused: agents drive the house as he
does. A line that only reads is told nowhere.

The house has a page of its own, [`home-site/`][home-site], served at
`/home/` beside the network page and fed by the same `/feed/net`: each
thermostat and TV drawn as itself, opened in place to its controls, each
value showing the `home devices` line that sets it, which a press
copies, and each game console on or away, on from the device records whose
roles say `game-console` and away from the `away` records served of the
record's `offline`, on a watch of their own, with no control of its own. Of
one away the feed passes only its id, name and when it was last on. It
changes nothing
itself, and names each device in a line by the
word net's finder takes back to it, as `home devices` does.

[home-site]: home-site/README.md

## The TV's Remote

`home devices NAME press KEY`, `home devices NAME apps [open|close APP]`,
`home devices NAME wake` and `home devices NAME power on|standby`
(`src/television/`, through Home's commands
in `src/home/`) act on a device the record names a television, or
one whose hardware address has a kept file, since a TV in standby says
nothing on its page and the daemon may have started since it last did.
They run from the command, or from the daemon only as a row's act asked
by a person's Return runs that very line, never on a round of its own,
since only a person or an agent asked to presses a key. The first key
it sends waits for Allow on the TV's screen as the command's does, said
in the daemon's journal rather than at a terminal, though not marked as
Home's: only a failed act's whole text is, its try line with it, in one
write, each line opening `net: home: ID:` with the device's id. A key
goes to the TV's first IPv4 address in the record. They answer `net.pressed/1` (`device`, `key`,
`allowed_now`), `net.apps/1` (`device`, `apps` with `id`, `name`,
`running` and `on_screen`, and `unsaid`, how many of the ids in
`apps.txt` net didn't learn either way of), `net.opened/1` and
`net.closed/1` (`device`, `app`, its id, `name`, `already`, whether it
stood as asked so nothing was sent, and `settled`, always true, since an
act that doesn't stand as asked fails instead), `net.woken/1` (`device`, `heard`, by
the TV's own page, giving its hardware address, saying on) and
`net.powered/1` (`device`, `power`, `sent`, `heard`: its own page saying
on after a wake or standby where nothing was pressed, or answering on
the connection its key went over, which says it answered, not that it
took the key; a wake to a TV with no address, or a TV in standby
answering nothing, can't be heard) under
`--json`. Power sets where the power key only toggles: on is a wake,
and standby presses the key only while the TV's own page, asked now
and again once where unanswered, gives its hardware address and says
it's on, never by what the record last said, which is up to a minute
old. A page saying standby, or none, leaves it with nothing sent;
another box's page, one giving no power, a TV eero gives no address,
being away, or this machine's own network refusing to send the ask
(down, unreachable, no address to send from) fails with nothing sent.
After the key the page is read for up to 10 s until it says standby or
goes unanswered twice running; a page still on, another box, a status
or one silence at the end fails as try again, since a TV going dark
may say on for a moment. It all runs under a lock per TV in
`$XDG_RUNTIME_DIR/net/`, which holds for one machine and one account,
so a second standby waits for it, saying so, then finds the TV gone; a
lock held past 55 s fails as another standby still under way, and one
that can't be had is warned of. The launcher's Standby row runs this
same line in the daemon, so it takes the lock too. A failed press
offers `power standby` again, never the bare key or a wake.

- Keys go over `wss://` on 8002 to `samsung.remote.control`, the only way
  a TV saying `TokenAuthSupport` takes them. Only the fourteen words in
  `television::KEYS` are sent; any other is refused before the TV is
  reached, so no word reaches a TV as a key code it wasn't meant to be.
- The first press makes the TV ask on its own screen whether to allow
  "net on" this machine's hostname, read at run time, and the press
  waits 35 s for Allow. Once allowed, the TV hands a token, and later
  presses carry it and ask nothing. One deadline holds the TLS and
  WebSocket handshakes and the wait alike: `Due` gives each read and
  write only what's left of it, so a TV slow to answer or trickling a
  byte at a time fails once, at the end. After the key the channel
  closes as WebSocket does, waiting up to 1 s for the TV's close.
- Only a first press, carrying no token, waits on Allow, so only then is
  a refusal a Deny (`Refused`) and a silence to the deadline a missing
  Allow (`Unanswered`). A TV refusing the token it handed (`Forgotten`)
  has its token forgotten and its pin kept, so the next press asks Allow
  of the same TV; where the token can't be forgotten, the failure says
  so and offers pressing again, which tries the forgetting again and
  keeps the pin the TV just proved. One going quiet after a token was
  carried broke off.
  A token the TV hands is kept even when the key then fails to go.
  TLS or WebSocket spoken otherwise than a TV speaks it fails as
  `Failed` with no retry, since a retry reaches the same.
- `apps` takes no channel and no Allow. Samsung's TVs since 2022 don't
  answer the channel's `ed.installedApp.get`, so there is no list to
  ask for; instead each app's own page on 8001, which needs no token,
  answers its id with the app's name and whether it's running and on
  screen, or a 404 where it isn't installed. net asks after each id in
  `television/apps.txt`, four at a time, each at most a second,
  following no redirect and read to 4 KiB. A name with a control in it,
  or past 100 characters, is no app's. A TV that says no app within
  ten seconds, or fails the first ask of each four with none
  answered, is listed again for up to 45 seconds, but only where its
  own page, giving its hardware address, says it's on, since a TV just
  woken says no apps for 10 to 40 seconds after that. A TV in
  standby, off or not the TV is listed once, so it fails in seconds; a
  box whose answer isn't a TV's page is refused unasked. A list is
  listed again only while some id went unasked or failed for a
  reason that may pass (a timeout, a 5xx, a 408, a 425 or a 429), never
  one refused or answered otherwise at every id. Still silent, it fails as
  its page said: on, offering `apps` again, or refused if each app was,
  for good; another hardware address (a cabled TV's Wi-Fi one) or
  standby, `wake`; no power, its look; this machine's network down,
  said so. One that says some lists them, and says how many ids net
  didn't learn either way of, refused, cut short or not reached in time.
  Away, nothing is asked. They're said with the app on screen first,
  then those running, then the rest by name. An app not in the list
  isn't found.
- `apps open APP` and `apps close APP` (`television/open.rs`) take no
  channel and no Allow either: the same page opens its app on a POST and
  closes it on a DELETE. Away from home, by the record, nothing is
  asked. Otherwise the TV's own page is read first, given two seconds
  as the daemon gives it and asked once more if unanswered, and nothing
  more is asked unless it gives the hardware address eero lists the TV
  by and says it's on, so a box given its address on another network
  before the record says so, or at home since, is sent nothing. It's
  read again just before the act goes, as the sweep may take seconds,
  on a fresh connection each time. Only a 200 is a page: a box
  answering with another status, a redirect included, isn't the TV;
  a page saying no power
  is refused as not saying it's on, apart from one saying standby; a
  cabled TV, saying only its Wi-Fi address, is refused, as the daemon
  doesn't look at one. The app is named by its name, in any case, or
  its id, and looked for among those the TV says it has: the ids a look
  heard it names, with their app's others, asked once, else every app,
  listed as above, the daemon's under the TV's turn listed once, so only
  an id it owns to is sent. Ids `apps.txt` lists under
  one name are one app's, so the one on screen, else running, else the
  first is taken; two apps of one name otherwise are refused, naming
  each id. A close of an app named by its name and found idle exits
  `TryAgain` while net didn't learn either way of another of its ids,
  for any reason, as that one may be the app running; an open goes by the id
  found, and an app named by its id is that id alone. A TV refusing at
  each ask to say of one of an app's ids leaves a close of it by name
  at `TryAgain` while it's idle by another, since net can't tell whether
  it runs by the one refused. A word not found exits `TryAgain` only
  while an id it may be went unsaid, as on a TV just woken. An id net
  knows, or a name `apps.txt` lists, may be only its own ids, and waits
  on any net didn't learn either way of, for any reason, as a TV just woken may
  refuse one; a TV without the app that refuses one of its ids at each
  ask leaves it at `TryAgain` at each try, with no end, as does a TV
  slow on that id at each ask. Nothing names the id or why, so a caller
  gives up by its own count of tries. Any other word may be the
  TV's own name for any id, as the TV names its apps itself, so it
  waits only on one unheard: its ask timed out, failed or was put off
  by a 5xx, a 408, a 425 or a 429, or was left unasked; not where the
  TV refused to say by another 4xx or gave a page no app's, as it may
  answer so at each ask, and a typo's wait would never end. An id the
  TV hangs on or puts off at each ask, or a TV too slow for the whole
  list, may leave one unheard at each try. One already on screen,
  or neither running nor on screen, is said so with nothing sent. The
  act is reached within a second and given five to answer, as a TV may
  answer once an app begins to start. Its page is then read every half
  second until it's on screen, or neither running nor on screen, or ten
  seconds pass, which exits `TryAgain`, saying whether the TV took it
  and whether it answered after. Only a connection never made leaves
  the act unsent, this machine refusing to make one included; any other
  failure, a wait run out or a connection dropped once the act went, is
  read the same way, since it may have been taken, and is said with
  what failed. Naming no app is refused before the TV is looked at.
  Only a 2xx is taken; a 404 is the app gone since the list, and any
  other status, a redirect included, is the TV refusing.
- The TV's certificate is self-signed, so it's pinned on first use by
  its SHA-256 and any other is refused (`NotTheTv`), rather than any
  certificate being trusted each time. A reset TV shows a new one; the
  refusal names the file to remove once the TV was reset, and offers no
  command, since forgetting the pin trusts whatever answers next. Only a
  kept file that won't open as a TV's is offered `rm`; one net can't look
  at, or a `systemd-creds` that won't run or seals nothing now (asked by
  sealing nothing), says so instead.
- Try lines name the TV by its id, which `views::find` takes first, so
  they reach it even where another device shares its name. While a
  record from the last two minutes has neither the modem nor the switch
  heard for two reads in a row, this machine is likely away from home: a TV
  that isn't heard, or a certificate not the kept one, says so rather
  than blaming the TV, and a first press isn't made, since it would pin
  whatever answers at the TV's address. A press with a pin kept still
  goes, since the TV answers while only the modem is off. A switch read
  as signed out counts as unheard, since its reader says so of any web
  server at its address that doesn't show the switch's status; a stale
  record, or one minute's missed read, says nothing of away.
- The token and the pin are sealed with `systemd-creds --user` under
  `$XDG_STATE_HOME/net/televisions/`, one file named by the TV's hardware
  address and sealed under a name of its own, as eero-daemon seals its
  session, so a fenced agent can't read them and one TV's file can't
  stand in for another's. A half-made file goes when sealing fails, and
  one a stopped net left goes the next time its TV is kept, once it's
  far older than a seal takes, so the sweep never takes the file of a net
  sealing in another pid namespace, whose pid /proc here doesn't show.
- A TV in standby answers nothing, so `wake` sends Wake-on-LAN to its
  hardware address, broadcast and to its last address, then asks its
  page about once a second, each ask at most 2 s, until it says `on` or
  15 s pass, sending the wake again before each ask after the first,
  since Wi-Fi can lose an unacknowledged broadcast. A TV with no
  address is sent it by broadcast alone, answered `heard` false. Away
  from home nothing is sent, and another box answering at the address
  is said as such. A TV on Wi-Fi hears a wake only with Power On with
  Mobile on, which the refusal says.

Its tests talk to a TV played on a local socket without TLS
(`remote_tests.rs`); no real TV is reached by any check.

## HomeKit Accessories

`home devices NAME pair [CODE]`, `home devices NAME forget [here]`, and
`home devices NAME read`, `mode`, `heat` and `cool` (`src/homekit/`) pair a
HomeKit accessory
with this machine directly, as a controller of its own rather than
through an Apple home, unpair it, and read or set a thermostat through
it. Like the TV's acts, they run from the command, not the daemon, and
wait 20 s at each step, since pair-setup's proof is slow work for an
accessory. `pair` with no code reads it from standard input, prompting
when a person is there, so the code stays out of the shell's history
and an agent can pipe it. `forget` removes this machine's pairing on
the accessory, over a verified session, then the kept pairing. One that
proves itself at verify's M2 and then refuses this machine's proof at
M4 (`Forgotten`) no longer knows this machine, so it's forgotten here
too; a pairing that won't open is forgotten here anyway, and the answer
says to disconnect it on the accessory's screen. An error said before
M2's proof counts for nothing, since anything at the address can say
it. M4 is in the clear, as HAP lays it out, so one on the path that
passes M1 and M2 through could still forge it: that costs pairing anew
with the code on the accessory's screen, and reaches nothing, which is
why `Forgotten` alone of M4's refusals is said as the accessory's word
and acted on, where the others, steering Joel to its screen, are
hedged. Every
other miss keeps the pairing and fails by what kept it, offering what
could change the outcome. `forget`, asked again, is offered where the
accessory broke off, put the ask off (HAP's busy or back-off, or HTTP
429 or a 5xx, at verify or at remove-pairing; a three-digit status of
600 or more is a refusal), or its answer to forgetting was lost or
can't be read, which the next ask settles; why then says in words that adding the word "here"
forgets it here alone, for an accessory that keeps on, and names no
command, since only the try line is drawn whole to copy. The failure
reads the same at every ask, so a machine that follows the try line
bounds its own retries. `forget here`, which
forgets it here alone, is offered where the accessory couldn't be
asked, wouldn't be asked (HAP's too many tries among them, since it
takes none until it's reset), refused to forget (by HAP's error or an
HTTP status), or couldn't prove itself, since one reset on its own
screen signs with a new key; withholding it there would stop no
impostor, which is offered it by going silent. It's offered too where
the key net keeps won't open, which pairing anew mends. Nothing is
offered where verify's answer is HTTP but unlike HAP, at any step, or
a key net draws afresh failed; inside the session the answer is the
proven accessory's, so one unlike HAP there is a refusal to forget.
An answer in the clear that isn't HTTP (`HTTP/`, a version, then a
three-digit status from 100, spaced by blanks) reads as broken; one inside the session
that opened under its key yet won't read as HTTP net holds came from
the proven accessory, which may have forgotten before answering, so
it's said as unreadable, naming the accessory, and asked again. A
frame there that didn't open, or that says it's longer than HAP
allows, proved nothing, so it's a lost answer whose reason names no
sender: HTTP marks its own refusal with a type of its own
(`http::is_unlike`), which the session's refusals don't share.
HAP's too many tries, another home's pairing and a full list of
pairings, each steering Joel to clear the accessory on its own
screen, are said as what answered at its address says at pair-setup
and verify, since nothing may have proved itself before M2, and M4,
which comes after the accessory's proof, travels in the clear; at
remove-pairing, inside the session, each is said as the error it is,
since pair's reading can't hold for an accessory that just took this
machine's pairing. An advert is unproven mDNS, so
what it says of pairing is said as the advert's word. Its `sf` is HAP's
status flags, a number whose lowest bit says it's paired with nothing,
so `sf=1` and `sf=5` (a fault found) are open; one whose bit is clear
says it takes none now and that one paired already, with a home or
with this machine before, is disconnected on its own screen first. A
TXT without flags, or with flags that aren't a byte in decimal digits
(a sign, a blank or 256 isn't), says so at every ask and is refused;
one whose TXT didn't come though pair's ask asked for it by name is
asked again, with restarting the accessory as the way out.
An HTTP status other than 200 is read for HAP's error in its body
first, and said with the path it answered. A refusal at
remove-pairing comes after the accessory proved itself, and is said
so. A pairing that merely can't be opened now, systemd-creds not
answering, is never deleted.
They answer `net.paired/1` (`device`, `accessory`), `net.forgotten/1`
(`device`, `accessory_forgot`, `why_not`) and `net.thermostat/1`
(`device`, `temperature_c`,
`humidity`, `running`, `mode`, `target_c`, `heat_below_c`,
`cool_above_c`, `sensors`) under `--json`.

- An accessory picks a new port at each start and says it only over
  mDNS, so each act asks the accessory's own address on 5353 from a
  port of net's, unicast-answer bit set, rather than 224.0.0.251, whose
  answers a firewall may drop (`discover.rs`). Its TXT says whether
  it's open to pairing (`sf`'s lowest bit) and may come apart from the
  SRV, so the two are joined by instance name, the first SRV's
  instance being the accessory's and nothing else kept once it is.
  Only pair reads the TXT (`advert`) and waits for it, asking it by
  name at each round after, two rounds at least; verify and every act
  after it end at the port (`listening`). An ask is four half-second
  rounds, six where the SRV comes late, each read waiting only what's
  left of its round. A datagram is the accessory's by its source
  address alone, so a forger on the link can refuse a pair or miss a
  read, but never pairs: pair-setup and verify prove the accessory.
- Pairing is HAP's pair-setup: SRP-6a over RFC 5054's 3072-bit group with
  SHA-512 proves the eight-digit code both ways (`srp.rs`), then each
  side hands the other its long-term Ed25519 key, signed, sealed under
  keys HKDF-SHA512 draws from the SRP key (`pairing.rs`). Each act after
  is pair-verify on a fresh X25519 key, and HTTP inside frames of at most
  1024 bytes sealed with ChaCha20-Poly1305, a count per direction as the
  nonce (`session.rs`). An accessory that can't prove the code, or signs
  with another key than the one kept, is refused as `Forged`.
- An accessory outside an Apple home takes one pairing at a time, so one
  still in a home, or holding this machine's pairing from before, refuses
  (`sf`'s lowest bit clear, or HAP's error 6) and the refusal says to
  disconnect it on its own screen. Its maker's app is untouched.
- The pairing, this machine's controller key and the accessory's key, is
  sealed as a TV's token is (`television/kept.rs` `keep_text`), under
  `$XDG_STATE_HOME/net/homekit/`, one file and one controller key per
  accessory, by its hardware address. The code is never kept.
- An Apple TV pairs the same way over Companion Link (`src/companion/`),
  its four-digit code shown once asked, kept under `net/apple-tv/`.
  Paired, `press`, `apps`, `apps open` and `power` go over its sealed
  session (`remote.rs`). No app is said running (null); an open answers
  `net.launched/1`, confirming nothing; `power` presses its wake or
  sleep key, heard once `FetchAttentionState` agrees.
- A thermostat is the `/accessories` answer's Thermostat service (`4A`),
  every type read in HAP's short form (`thermostat.rs`); an accessory
  with a temperature or occupancy sensor and no thermostat is a room
  sensor. `heat °C` writes the auto range's low end, and the one target
  too while heating; `cool °C` the high end, and the target while
  cooling; `mode` its mode. Home holds the set points' bounds.

Its tests pair with an accessory played in-process, working each step as
HAP's accessory side does (`pairing_tests.rs`); no real accessory is
reached by any check.

## The Switch's Reader

A TP-Link Easy Smart switch shows its ports only once signed in, and its
admin password lets its holder mirror ports or change VLANs, so it never
reaches Joel's account, where every agent runs. `net switch-reader
ADDRESS` (`src/switch_reader.rs`) runs apart, as the system service
`net-switch` (`nixos.nix`) under a user of its own, on a machine that sets
`jitsusama.net.switch.address`. It holds the password as the encrypted
credential `/etc/credstore.encrypted/switch-password`, written by hand with
`systemd-creds encrypt`, and reads it as `$CREDENTIALS_DIRECTORY/switch-password`;
it may reach the switch's address and nothing else.
Each minute it reads four status pages one at a time, since the switch
drops a reply when asked for two, and asks for a page up to five times
when it answers nothing, the pause doubling from 300 ms, since its drops
come in bursts. A page it hung up on, taking the connection and closing
it without a reply, is asked again past five tries until the round's 45 s
are spent, the pause stopping at 4.8 s: the switch is up then, and its
bursts of hang-ups outlast five tries but end within the minute. Every
page read in a round, after a sign-in too, shares the 45 s, so hang-ups
lengthen a round by at most 45 s and a last ask of up to 5 s however many
pages it reads; past that, each page still to read gets only its five
tries, as every page did before.
System Info is read first, and the read stops there when it holds no
status, since a signed-out switch may hang up on the other pages rather
than serve its sign-in form. It signs in only then, once
the switch's session has ended, because the sign-in is plain HTTP and
puts the password on the home network in the clear. It signs in only
where the kernel's neighbour table lists, for the switch's address, the
hardware address the switch first served its status from, kept in
`$STATE_DIRECTORY/hardware-address`: another network may use the home's
range, and a box there holding the address would otherwise be handed the
password, for anyone on that network to read. The table is asked again
at each sign-in once its connection is made, so it names the box that
connection reached, as a round may span a lid shut and opened elsewhere.
A status is read as the switch's only where the table names the kept
box, or any box before one is kept, at the first read and after a
sign-in alike: a box off the network, answered for by a gateway, is
never listed, and at home the switch just answered. Elsewhere the report
says the switch is unreachable and why, then what removing its kept
file away from home would send where, and last how a switch replaced at
home is learned anew, so a terminal cutting the reason short cuts the
way out before the warning. A neighbour table that can't be read lists
none, and the journal says so at the start.
Before the switch has ever served a status, every box the table lists
at its address is sent the password, each round, until one serves a status; so the reader
must first run at home, as a machine is set up, and its kept file must
be removed only there. Removed on another network, the password goes to
whatever holds the switch's address there, which the report's way out
and the journal's start line both say, the warning before the way out
and the file's name last, so a line cut short drops the name first. The
journal says at each start which box is kept and where. This keeps the password from boxes not
claiming the kept address, not from one on the home network that does:
the hardware address is no secret there, so a box claiming it is still
sent the password, in the clear, for as long as the switch signs in by
HTTP. Where another box answers, the report, which any account may
read, names the kept address as well as that box's.
The kept address is never replaced by a status, which takes no secret
to serve, so a box elsewhere serving one gets no sign-in; a kept file
that's empty or can't be read trusts no box until it's removed, which,
as for a kept address, is done only at home. The file is read again each
round, so a new switch is learned once it's removed, without a restart,
except while a keep is failing, when the file is left unread until the
keep is written over it.
It's written to the disk before it's put in place, since an empty file
left by a power cut would trust no box. A keep that fails is tried each
round until it's written. Each change of what
the switch reads, and why, goes to the service's journal. It writes
`$RUNTIME_DIRECTORY/report.json` with only what the pages show: the
password, the sign-in and ureq's own error words never go in it.
With no credential the report says signed out, and nothing else changes.
The report says when the switch last served its status, `answered_at`;
where it isn't answering, the first round of that state, `since`; and
how long of that the reader heard its pages unanswered, `silent_for`,
all kept in `$STATE_DIRECTORY/spell.json` (`src/switch_reader_spell.rs`)
so a restart goes on with the silence it's in. A silence begins anew on
a change of state. Its count adds the time between two rounds at home
whose pages didn't answer, when they're no more than five minutes apart
by the wall clock; more, as a suspend, a boot or a long stop leave,
pauses it, so its hour is of rounds the reader made, not time it slept
through, and a laptop that sleeps between sittings goes on with it. A
round is at home where the narrowest of the kernel's routes holding the
address (`/proc/self/net/route`) reaches it directly over a wired or
Wi-Fi card (the link's `type` in `/sys/class/net`, and a `device` beside
it) or a link standing on one (a bridge, bond, VLAN, macvlan, MACsec or
any other whose `lower_` entries lead down to a card; a lower gone since
the listing is none), read before and after the round, not through a
gateway, a tunnel (a VXLAN, over a card or not, as its `uevent`'s
`DEVTYPE` names it, or a link with a VXLAN and no card beneath it, as an
overlay's bridge with its guests' links, the journal naming the VXLAN;
but a lower that can't be read outweighs the tunnel, as home; every kind
not named a VXLAN is looked under, since the kernel names only some
kinds), a modem,
a link on no card (a container's bridge, a veth or a tap), a default, a
refusal or a route on no link, as a blackhole's.
A link whose card the kernel doesn't list beneath it, as a macvlan whose
card is in another namespace or an Open vSwitch bridge's own port, reads
as one on no card. One away, where pages go unanswered
as surely, pauses the count too, and its report gives none, so net says
nothing of a round made before the network is up. Only the main table
is read, so a throw, which hands the address to a later rule's table,
is taken as away too, and a phone's USB tether, which has a device of
its own, as home. Where rounds are made goes to the journal as the
reader starts and at each change. Routes or a link it can't read,
what it names first being the one to look at, or an address that isn't
IPv4, count as home, as every round did before, and the journal says
so. A round
at home with a stranger at the address more than five minutes after
the last whose pages didn't answer ends the count; sooner, it neither
adds nor ends it. The file is written as a silence begins, changes kind
or ends, each two and a half minutes while rounds at home are heard,
at a restart's first round, and once an hour while the switch answers:
a restart within two and a half minutes of the last heard round goes on
with all of the count, a later one loses at most two and a half minutes
of it, and a restart says its last answer within the hour. Each write
goes onto the disk before it's taken as made, since a power cut just
after one that didn't could leave the one file empty. One there but
unreadable or not a spell, as such a cut leaves it, is said once, at the
first round, by what's wrong and where rather than by its words, and
counted anew from it. A file from a reader before the count begins it anew once.
A change is journalled once, so a silence that stays goes unsaid after
its first round, as it did from 9 to 15 Dec while the switch's pages
were stopped and it went on switching. So once it has heard its pages
unanswered for an hour the journal says, once a silence, how long and
when it last answered, and that turning it off and on at its plug mends
that;
signed out, which wants a password, or with a stranger at its address,
it says nothing more. net's daemon takes `since` and `answered_at` as the
switch source's `since` and `read_at`, keeping its own later last answer.
Where a report it takes, written in the last five minutes by the wall
clock, says it heard the pages unanswered the same hour, with the modem
answering, so at home, it names the switch worth a look
(`switch::unanswered`). No report, one stopped or one left from a lid
shut away names nothing, since no hands at the switch mend those: the
source's reason says them. A report whose pages didn't answer also gives
the hardware address kept and the address read, `hardware` and
`address`, so where eero lists the kept box at another address, the
concern says where rather than the plug, and that any box may claim it:
setting the machine's `jitsusama.net.switch.address` to it, once the box
there is seen to be the switch, is what reaches it. Home is judged by
the route and its link alone, so another network on the same addresses,
over a wired or Wi-Fi card, counts as home.

## The Views

Every view reads the record alone, never a source, so it answers at once
and the same way away from home. `src/views/` draws each as a function
of the record, the time, a pen and the room, so its tests set every
width without a terminal; tables and facts come from the terminal kit.
A device's page is `device.rs`, what its sources say in their own
words is `said.rs`, what the line carried over the last day is
`carried.rs`, and the game consoles off the network are `offline.rs`.

A client is a game console where eero's kind says `game_console`, or
where eero gives no kind, calls it generic or an unknown computer, and
its host name starts `steamdeck`, SteamOS's own: a host name is the
device's own choice, so it never outranks a kind eero knows. One eero
lists as off the network is kept beside the devices in the record's
`offline`, with `since`, when eero last saw it on, an empty list while
there are none or eero's record can't be read, so a reader checks
eero's source before taking it as none: it has no address, link or
radio to draw, so the page draws no device for it. A device off that
only joins, as a phone gone out, isn't kept. One that's on is kept on
alone, by its address; but a console docked on a wire joins by the
dock's address while eero keeps its Wi-Fi one off, or the other way
about, and one put away from both leaves both off. A console has one
Wi-Fi radio but may sit in more than one dock, or on an adapter, each
with an address of its own, so a console of a name, on or off, takes
every wired address off of that name and one Wi-Fi address besides
its own radio. One on Wi-Fi takes none, so two of one name on Wi-Fi
are two consoles. One on takes only a Wi-Fi address last on before it
joined, by eero's `first_active` (when its session began, as eero
wrote it in December 2026), give or take ten minutes, since one last
on later was on beside it, so it's another console's; so one docked
takes the Wi-Fi address it left as it docked, the latest last on
before it joined, whichever of two of its name was put away first. One
on Wi-Fi takes a dock's address off whenever, since a Steam Deck's
Wi-Fi may stay joined while it's docked, so a second's dock unplugged
while it was on is taken for its; one on a wire takes it by the same
time as a Wi-Fi address, as a console isn't on two wires at once, so a
second of its name on a wire stays off. That gives up one case: a
console carried from one dock to another inside a session eero never
ended is listed as a second off until the session begins again. A
dock's address off goes with the console off whose Wi-Fi was last on
latest before it, or, last on before any, nearest after it. One off is
said by its address last on latest, with that time. A session begins
again when a node restarts or a wire drops, so after either a console
docked takes the latest Wi-Fi address of its name again, as with no
time. What the times can't tell apart is a second console of a name
put away before one of its name joined: it's taken for that one's. So
once a console has sat docked a week, eero has dropped its own Wi-Fi
address, and a second of its name put away from Wi-Fi before it docked
is taken for it until the first leaves its dock. A row eero gives no
time can't be placed, so it's taken last, by any console of its name;
and a console on with no time takes the latest. The fold also needs
both rows named alike in eero's app: a nickname on one alone keeps a
docked console listed off too, until both carry it. Each guess it
makes hides a console off rather than listing one twice, but one: a
console whose Wi-Fi stays joined more than ten minutes after it docks,
then drops, is listed off by that address too while it's docked. eero
listed only devices seen in the last seven days when asked on 14
December 2026 (the oldest of 24 a week back), so a visitor's console
leaves within the week; that is eero's doing as seen, not net's. A
record with a `game-console` role can't be read by a net from before
the role, which says so (69) until its daemon writes the record anew.

- `net status`: how each source answers and how long ago, how many devices do
  what, each concern but the ceilings in net's words beside its kind
  under Worth a Look, the ceilings under The Internet, since they're the
  line's speed rather than a fault, then what the line carried over the
  last day each way: its bytes, average, share of the line's speed and
  busiest hour.
- `net status` also names each game console off the network, with how
  long ago it was last on.
- `net devices`: one line per device, its roles, address, time up and
  model; a narrow terminal drops the model, then the time, then the
  address. Below it, a game console off the network is a line of its
  own, with when it was last on, its roles and model, the model then
  the roles giving way. `--json` lists them as `offline`.
- A game console off the network asked for by name, hardware address
  or id is refused (69) as off, saying how long ago eero last saw it
  on, and, where eero isn't answering, when it last did, and from a
  record over five minutes old when that was read, since it has
  nothing more to show. A device on is found by its id first, then an
  address or hardware address, bare or as `mac:` and it in any case,
  then by name, an off console's id and hardware address coming before any name, so
  a device named for one isn't taken for it; the same word finds a
  console once it's back, by either address where it was docked. Only
  a game console is refused as off: another device eero no longer
  lists is no device of net's, so it isn't found (66).
- `net devices NAME` (`device` too): one device in layers. What any
  device can say, its ports and radios, the links it's on, a modem's
  channels and log, a receiver's volume and what it's doing, a
  printer's ink, what it's doing and the pages it has printed, a
  television's power and the app on its screen, that the TV didn't say
  its power, or that it isn't answering as a TV, a thermostat's figures, its room sensors and,
  while it's silent, when it last read, then what each source says that those didn't, in
  the source's words. A list of records or a series of readings is left
  to `--json`, which keeps every source's detail whole, but for a
  printer's statuses, read field by field as HP names them; its usage
  counters and settings are left there too, as is what describes a
  maker's file rather than the device (HP's versions, schemas and alert
  counter). A source's section says each
  path once: its lone facts first, then each group of facts under a line
  of the path they share, two cells in, and so again at every depth.

A name is matched in any case, and any of a device's addresses or its
id always works. eero can give two devices one name, so a shared name
is refused (64) with each one's address and access point, offering the
first one's address to type; where devices share an address too, each
one's id follows and is what's offered. An unknown one is refused (66)
with the nearest. `--json` answers
`net.network/1`, `net.devices/1` or `net.device/1`, each time in RFC
3339 (docs/commands.md). No record yet ends 69, pointing at
`systemctl --user status net`.

## The Uplink

`net uplink` says who filled this machine's own uplink over the last
5 s, which no device's record can: Joel asked on 2026-11-15 why so much
goes up, and the answer was by process and destination, which only this
machine's sockets hold. `src/uplink/` reads every TCP socket and what it
has sent from the kernel's socket diagnostics over netlink (`diag.rs`),
not by running `ss`, since a program per sample is the slow way and the
daemon will sample often. It finds each socket's process through
`/proc/*/fd`, once per new socket (`owners.rs`), and tells two things
apart (`purpose.rs`): what the bytes are for (agent sessions' model
requests, builder tunnels, image pushes, backups, git, other) from the
process and its cgroup, and whose they are, Joel's apps or the agents'
slices, from where systemd placed it. A peer on this network never
reaches the uplink, so it's left out. What the sockets don't hold, UDP
such as QUIC, headers and a VPN's own wrapping, is said as unattributed
rather than spread over the rest, and another user's sockets, root's
included, have no owner to read and say so. `--json` answers
`net.uplink/1`, with Joel's share and the agents' to the nearest 5% for
a glance to show.

The daemon serves the same report on net.sock as the sole `uplink`
record, on Linux only. It's read every 5 s on a thread of its own, and
only while a watch asks for the uplink, by its kind or its key, since
reading every socket's owner costs more than a record nobody shows is
worth. When the last such watch ends, the record goes, so the next
watch never hears an old one. `Served` in `src/serve.rs` holds the
network's records and the uplink's together, since daemon-serve is
handed every record at once and drops any left out.

## Changing It

[`contract/`][contract] holds a real modem's pages and a real switch's,
their addresses and serials replaced, and `src/collect.rs`'s tests collect
them with eero's golden record into the golden record. The reader's tests
run it against a stand-in switch on a loopback port, which serves the
contract's pages only once signed in. After a change that's
meant to move it, `NET_BLESS=1 cargo test` writes it anew; read the
diff before committing it. With `-- --include-ignored` the same run
writes the made-up house the network page's tests read
([`site/tests/net.json`][house]) from its devices, links, sources and
internet, each way out and concern worked out as a round does and the
records split as `src/serve.rs` serves them, and under `before_eero` what
the round before eero's daemon has written its record tells otherwise.
One test holds the house to that, so the page is never tried on a record
net couldn't tell. It is marked to be left unrun, since net's package is
built without the house: `the-network-pages-house-is-one-net-serves`
runs it beside the house, so a change to the page's house builds that
check and no new net. `cargo` runs from the dev shell:
`direnv exec ../.. cargo test` here.

[record]: tests/network.json
[daemons]: ../../docs/daemons.md
[serve]: src/serve.rs
[contract]: contract/README.md
[house]: site/tests/net.json
