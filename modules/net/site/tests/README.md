# The Network Page's Tests

What proves the network page, each in the cheapest tier that can show it.

| File                         | Proves                                                  | Run by                    |
| ---------------------------- | ------------------------------------------------------- | ------------------------- |
| `model.test.ts`              | net's records read into a network, the unread named     | `network-site-holds`      |
| `storeys.test.ts`            | which storey a device is on, their order, the joins     | `network-site-holds`      |
| `worth.test.ts`              | what is worth a look, and the row it is said on         | `network-site-holds`      |
| `outline.test.ts`            | a row's name, words and one figure, windows, finding    | `network-site-holds`      |
| `trace.test.ts`              | a trace's stops by Wi-Fi, by wire, no rate, no way out  | `network-site-holds`      |
| `line.test.ts`               | the channels as bars, and the modem's page              | `network-site-holds`      |
| `marks.test.ts`              | the marks as markup, fifteen windows inside the walls   | `network-site-holds`      |
| `draw.test.ts`               | the outline's rows, opened in place, every name words   | `network-site-holds`      |
| `where.test.ts`              | where an address lands, what it opens, what it says     | `network-site-holds`      |
| `standing.test.ts`           | the foot's line, and what stands where nothing's drawn  | `network-site-holds`      |
| `hearing.test.ts`            | what a watch couldn't read, said until a whole answer   | `network-site-holds`      |
| `words.test.ts`              | figures, times and names as words, rates as net's       | `network-site-holds`      |
| `mycelium.test.ts`           | the node's machines and the cells running on each       | `network-site-holds`      |
| `network-reads-live-test.py` | the page live in Chromium, beside stand-in daemons      | `network-site-reads-live` |
| `house.ts`                   | the made-up house as the node tests read it             | `network-site-holds`      |
| `net.json`                   | the made-up house: the stand-in net's records           | both                      |
| `node.json`                  | the stand-in node's one machine and its two cells       | `network-site-reads-live` |
| `rates.json`                 | the rates net's `figures.rs` is held to as well         | `network-site-holds`      |

The node tests run in Node's own runner, with no browser; the live test serves
the page Nix builds through the real local sites' server
(`modules/local-sites/tests/live_page.py`).

The house in `net.json` is three storeys under made-up names, told as net's
daemon tells it at one made-up moment (its `now`): Upstairs reaches the main
floor by Wi-Fi, over a link with no rate, and the main floor reaches the
basement's router by wire; a busy radio, a faintly heard printer, a channel
losing data and one the modem gave no reading for; a device with no way
out; a switch on no link; and three devices at rest. The node tests read its
times against that moment, and the live test moves them to its own now.
