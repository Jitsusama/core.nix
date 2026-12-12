# The Code Page

The Code page, served at `http://sites.localhost:8484/code/` and drawn live
from the repos daemon (`repos serve`) through the local sites' `/feed/repos`.
It is built on the local sites' kit by [`site.nix`][site], which leaves this
note behind.

| File          | What it holds                                                  |
| ------------- | -------------------------------------------------------------- |
| `site.ts`     | the page: its watches, its own keys, its folds and its find    |
| `model.ts`    | the daemon's records and the mycelium's cells read as a grove  |
| `outline.ts`  | which repositories are active, each one's phrase, a row's name |
| `draw.ts`     | the outline drawn, each row opened in place under itself       |
| `words.ts`    | how its words go into markup, the facts and the ways out       |
| `marks.ts`    | the marks: a repository's tree, a leaf, a bud, a thread        |
| `listed.ts`   | which of a season's trees are listed before the rest is folded |
| `joins.ts`    | how the cells at work join one repository to another           |
| `using.ts`    | what works in each repository, and how its use is said         |
| `weight.ts`   | what a checkout's git store weighs, and whether upkeep is due  |
| `unread.ts`   | what the daemon's sources couldn't read, as the foot's words   |
| `head.ts`     | the tab's title and the one line at the foot                   |
| `address.ts`  | where the address lands, and what it says as rows open         |
| `mycelium.ts` | the cells at work, live from the node, and their homes         |
| `homes.ts`    | where another site is home to a thing, by the sites' rows      |
| `asking.ts`   | when the sites are asked again where the cells are home        |
| `page.ts`     | the page's parts found, written, pressed and copied from       |
| `timing.ts`   | the page through time: ages, paced draws, the room it keeps    |
| `index.html`  | the page, and `site.css` its styles                            |
| `marks.css`   | the marks, alike wherever they're drawn                        |
| `index.md`    | its Markdown twin, with `llms.txt` for a model                 |
| `favicon.svg` | its mark, a tree on its ground                                 |
| `tests/`      | each reading tried in Node, and the page tried live            |

What any outline does is not Code's own but the kit's, which `site.ts`
reads. [`outline.ts`][rows] finds a row and marks the one the cursor is on.
[`walk.ts`][walk] holds the cursor and what is open, opens a row in place
while the others step back, holds the order of a drawing and says the keys
that walk it; `site.ts` hands it Code's own writing of the rows, its folds,
its address and its find. The port between the two is said whole in the
[kit's README][port].

[port]: ../../local-sites/kit/README.md#a-page-drawn-as-an-outline
[rows]: ../../local-sites/kit/outline.ts
[site]: ../../local-sites/site.nix
[walk]: ../../local-sites/kit/walk.ts
