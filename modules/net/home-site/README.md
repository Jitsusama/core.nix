# The Home Page

Your home, now: each device in the house that net asks itself, a
thermostat, a TV, a box net drives as a TV, a printer or a door lock,
drawn as itself at `sites.localhost:8484/home/`, with its controls where
they stand and the `home devices` line that changes each; and each game
console, on or away, with no control yet. It reads net's device records
over the sites' server's `/feed/net`, as the network page does, its
records of the consoles away, drawn only while that watch stands live,
and its lock records, listed last as `home devices` lists them. Its
sibling is the network page (`../site`), which keeps each device's links,
addresses and traffic; each device here but a lock links to its entry
there.

A press on a value asks net to set it, as the launcher does: the page
sends net's own ask (`{ask: home, do: set|press|open|close, ...}`) as the
sites' server's `home` act (`../../local-sites/src/house.rs`), which
passes it to net's socket in the person's name, once this browser is
proven his (the kit's `acting.ts`). An unlock is asked only at a second
press of the same value within five seconds, the first saying what the
second would do, and goes as net's sure unlock. Each unlock spends a
proving of the browser in the last minute, so one refused for that has
the page open the proving link again and say to press twice once the
tab says proven. Where the server takes
no act, or the browser isn't proven, a press copies the value's line
instead, and a load, an address or a key sets nothing.

It is a site of its own on the kit (`modules/local-sites/kit`), built by
`localSite` from this folder, so it imports nothing of the network page's:
what both need lives in the kit.

| File          | Holds                                                         |
| ------------- | ------------------------------------------------------------- |
| `index.html`  | the page: its head, the outline's element, its foot and keys  |
| `site.ts`     | the page's wiring: its watches, its walk, its keys and presses |
| `acting.ts`   | what a press comes to: an ask, an unlock waiting, or a copy, and the words for each |
| `model.ts`    | net's device and lock records read into the house             |
| `heard.ts`    | each watch's unread, consoles away, an address landing, the cursor in a gap |
| `outline.ts`  | what each row says, and each control's values with their lines and net's asks |
| `draw.ts`     | the outline's markup, opened in place                         |
| `marks.ts`    | the drawings: a dial, a screen, a pad, a printer, a padlock, control marks |
| `words.ts`    | figures, ages, a shell's quoting, and the word naming a device |
| `page.ts`     | the page's own parts: an element found, the outline written   |
| `site.css`    | its look, and what it is for, in its opening comment          |
| `index.md`    | the page as text, for an agent or a reader without scripts    |
| `llms.txt`    | what the page is, for an agent                                |
| `favicon.svg` | its mark, in its tint                                         |
| `tests/`      | its cases, in node                                            |

A thermostat's modes, bounds and step, a TV's keys and those net presses,
a box's power and a lock's bolt are the page's own copies of net's
(`Mode::ALL`, `homekit::{COLDEST, HOTTEST}`, `home::DEGREE_STEP`,
`television::KEYS`, `home::act::PRESSED`, `home::POWER`,
`home::locks::BOLT`), since the feed carries device records and not the
controls net declares for the launcher; a change to those in net is made
here too. So is the word that names a lock, looked for among the locks
first as `home devices` does.
