# The Home Page's Tests

What proves the home page, each in the cheapest tier that can show it: node,
with no browser, run by `home-site-holds` as the page builds, and one test
in a browser, `home-site-reads-live`, for what only a browser shows.

| File              | Proves                                                     |
| ----------------- | ---------------------------------------------------------- |
| `model.test.ts`   | net's device records read into the house, the unread counted |
| `kinds.test.ts`   | a printer, a box and locks read, said, named, drawn and asked |
| `acting.test.ts`  | what a press comes to: an ask, a copy, an unlock at a second press, and its words |
| `heard.test.ts`   | each watch's unread, consoles away, an address landing, the cursor in a gap |
| `words.test.ts`   | figures, ages, a shell's quoting, the word naming a device |
| `outline.test.ts` | each row's phrase, and each control's values and lines     |
| `draw.test.ts`    | the outline's markup opened in place, and the drawings     |
| `house.ts`        | the made-up house as the cases read it                     |
| `home-reads-live-test.py` | the page live in Chromium beside a stand-in net, at two widths in both looks |
| `house.json`      | the made-up house, record for record as net serves it, a TV's `apps` from its apps head on, and a printer, a box and two locks apart |
| `app-ids.json`    | the app ids net takes and refuses, which net's own case reads too |

The house in `house.json` is a thermostat heating, a TV on with an app on
screen, an eero and a phone only on the network, a game console on it and
one away, told at one made-up moment (its `now`). Apart from them, so the
cases before them read the house they were written for, are a printer
with its black ink low, a box that answered AirPlay, a front door locked
and answering and a back door unlocked that didn't answer; `fitted()` in
`house.ts` reads them in. A case changes one record and reads the rest as
they are. net's own case reads every record here as net tells it.

That the page is served and its feed reaches net is the network page's VM
test's (`tests/vm/sites/network-page-vm-test.py`), which asks for both
pages.
