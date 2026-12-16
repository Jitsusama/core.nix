# The Home Page

Your home, now: each device in the house that net asks itself, a
thermostat or a TV, drawn as itself at `sites.localhost:8484/home/`, with
its controls where they stand and the `home devices` line that changes
each, which a press copies; and each game console, on or away, with no
control yet. It reads net's device records over the sites' server's
`/feed/net`, as the network page does, and its records of the consoles
away, drawn only while that watch stands live, and changes nothing: no
load, address, key or press of it sets anything. Its sibling is the network
page (`../site`), which keeps each device's links, addresses and traffic;
each device here links to its entry there.

It is a site of its own on the kit (`modules/local-sites/kit`), built by
`localSite` from this folder, so it imports nothing of the network page's:
what both need lives in the kit.

| File          | Holds                                                         |
| ------------- | ------------------------------------------------------------- |
| `index.html`  | the page: its head, the outline's element, its foot and keys  |
| `site.ts`     | the page's wiring: its watch, its walk, its keys and presses  |
| `model.ts`    | net's device records read into the house                      |
| `heard.ts`    | each watch's unread, consoles away, an address landing, the cursor in a gap |
| `outline.ts`  | what each row says, and each control's values with their lines |
| `draw.ts`     | the outline's markup, opened in place                         |
| `marks.ts`    | the drawings: a thermostat's dial, a TV's screen, control marks |
| `words.ts`    | figures, ages, a shell's quoting, and the word naming a device |
| `page.ts`     | the page's own parts: an element found, the outline written   |
| `site.css`    | its look, and what it is for, in its opening comment          |
| `index.md`    | the page as text, for an agent or a reader without scripts    |
| `llms.txt`    | what the page is, for an agent                                |
| `favicon.svg` | its mark, in its tint                                         |
| `tests/`      | its cases, in node                                            |

A thermostat's modes, bounds and step and a TV's keys are the page's own
copies of net's (`Mode::ALL`, `homekit::{COLDEST, HOTTEST}`,
`home::DEGREE_STEP`, `television::KEYS`), since the feed carries device
records and not the controls net declares for the launcher; a change to
those in net is made here too.

Its acts, a press that sets a control rather than copying its line, wait
on the sites' server taking a page's act (its owner's to rule); until then
every control is read and drawn, never set.
