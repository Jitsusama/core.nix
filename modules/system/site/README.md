# The Machines' Page

The machines' page, served at `http://sites.localhost:8484/system/` and drawn
live from the system daemon through the local sites' `/feed/system`. It is
built on the local sites' kit by [`site.nix`][site], which leaves this note
behind.

| File          | What it holds                                                   |
| ------------- | --------------------------------------------------------------- |
| `site.ts`     | the page: its watches, its own keys, its address and its foot   |
| `page.ts`     | the page's parts: an element found, the outline set in place    |
| `model.ts`    | the daemon's records read as the system's parts and machines    |
| `ties.ts`     | a machine's ties to the other parts, read from its record       |
| `outline.ts`  | which row a machine falls in, and its square in a row's heap    |
| `readings.ts` | what is read of one machine: its readings, looks, name and days |
| `machine.ts`  | the words one machine is said in: its room, readings and pairs  |
| `rows.ts`     | the words of the rows for many, and of the parts across them    |
| `marks.ts`    | the drawings: a screen, a heap on its ground, meters and dots   |
| `draw.ts`     | the outline drawn, each row opened in place under itself        |
| `opened.ts`   | a row's own markup, a machine in a row of many, any one opened  |
| `address.ts`  | the page's address for a machine, and where it lands            |
| `index.html`  | the page; `site.css` its styles and `marks.css` its drawings'   |
| `index.md`    | its Markdown twin, with `llms.txt` for a model                  |
| `favicon.svg` | its mark, a sun over the horizon                                |
| `tests/`      | each reading tried in Node, and the page read live in Chromium  |

What any outline does is the kit's, not this page's, and `site.ts` reads it.
The kit's [`outline.ts`][rows] finds a row and marks the one the cursor is
on. Its [`walk.ts`][walk] holds the cursor and what is open, opens a row in
place and folds it away again, and says the keys that walk it; `site.ts`
hands it the page's drawing and its address, and leaves Escape out of those
keys, since nothing here is let go of by it.

[rows]: ../../local-sites/kit/outline.ts
[site]: ../../local-sites/site.nix
[walk]: ../../local-sites/kit/walk.ts
