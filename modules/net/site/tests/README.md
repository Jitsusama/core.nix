# The Network Page's Tests

What proves the network page, each in the cheapest tier that can show it.

| File                         | Proves                                                  | Run by                    |
| ---------------------------- | ------------------------------------------------------- | ------------------------- |
| `model.test.ts`              | net's records read into a network, the unread named     | `network-site-holds`      |
| `storeys.test.ts`            | which storey a device is on, what it carries, the joins | `network-site-holds`      |
| `worth.test.ts`              | what is worth a look, and the row it is said on         | `network-site-holds`      |
| `outline.test.ts`            | a row's name, words and one figure, windows, finding    | `network-site-holds`      |
| `own.test.ts`                | a thermostat's and a TV's own mark, figure and facts    | `network-site-holds`      |
| `trace.test.ts`              | a trace's stops by Wi-Fi, by wire, no rate, no modem    | `network-site-holds`      |
| `line.test.ts`               | the channels in use as bars, and the modem's page       | `network-site-holds`      |
| `marks.test.ts`              | the marks as markup, fifteen windows inside the walls   | `network-site-holds`      |
| `draw.test.ts`               | the outline's rows, opened in place, and what a find is | `network-site-holds`      |
| `line-drawn.test.ts`         | the line in drawn, a source silent, a read uncounted    | `network-site-holds`      |
| `markup.test.ts`             | every word of every record hostile, drawn as words      | `network-site-holds`      |
| `where.test.ts`              | where an address lands, what it opens, what it says     | `network-site-holds`      |
| `standing.test.ts`           | the foot's line, a silent source's words, the empty one | `network-site-holds`      |
| `hearing.test.ts`            | what a watch couldn't read, said until a whole answer   | `network-site-holds`      |
| `words.test.ts`              | figures, ages and names as words, rates as net's        | `network-site-holds`      |
| `mycelium.test.ts`           | the node's machines and the cells running on each       | `network-site-holds`      |
| `network-reads-live-test.py` | the page live in Chromium, beside stand-in daemons      | `network-site-reads-live` |
| `house.ts`                   | the made-up house as the node tests read it             | `network-site-holds`      |
| `drawn.ts`                   | the house drawn, and how a case reads its markup        | `network-site-holds`      |
| `net.json`                   | the made-up house, record for record as net serves it   | both, and net's own check |
| `node.json`                  | the stand-in node's one machine and its two cells       | `network-site-reads-live` |
| `rates.json`                 | the rates net's `figures.rs` is held to as well         | `network-site-holds`      |

The node tests run in Node's own runner, with no browser; the live test serves
the page Nix builds through the real local sites' server
(`modules/local-sites/tests/live_page.py`).

The house in `net.json` is three storeys under made-up names, told record
for record as net's daemon would serve it at one made-up moment (its
`now`): every field net tells, the ones a source didn't give as null, each
device's way out and every concern as net works them out, its sentences
included. Beside them, under `before_eero`, is what the round before
eero's daemon has written its record tells otherwise, as the first after
a login can be: the keys gone, eero's devices, every link and the
internet, and the records told another way, eero's source with the
daemon's own reason. `house.ts` and the live test make that minute's
house from it, `house.ts` refusing a record told under a key the house
holds none of, which it would leave out and the live test tell. One of
net's own tests holds all of it to the daemon
(`serve.rs`), with what each source always tells of a device: a role's
own block with its role, and eero as each Wi-Fi point's maker. What a
source keeps whole under `detail` isn't held: the house tells it of the
clients alone, and the page reads only when eero first saw each. That
test is run by `the-network-pages-house-is-one-net-serves`, beside the
house, since net's package is built without it, so the page is never
tried on a record net couldn't tell and a change here builds no new net.
After changing its devices, links, sources or internet,
`NET_BLESS=1 cargo test -- --include-ignored` in `modules/net` writes the
rest anew. Upstairs
reaches the main floor by Wi-Fi, over a link with no rate, and the main
floor reaches the basement's router by wire; a busy radio, a faintly heard
printer, a channel losing data, a wide channel down with no number and two
up the modem has switched off; a client heard on no link, so with no way
out; a switch on no link; and a thermostat heating upstairs and a TV on
the main floor, each with its own block as net asks it. What net tells
only now and then, a read
where eero counted no speed, a source that stopped answering, a modem
net didn't read, is each case's own change to that house. The node tests
read its times against its moment, and the live test moves them to its
own now.
