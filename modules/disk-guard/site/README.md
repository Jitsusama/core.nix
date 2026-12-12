# The Disk's Page

The disk's page, served at `http://sites.localhost:8484/disk/` and drawn
live from the disk-account daemon's records through the local sites'
`/feed/disk`. It shows where every gigabyte on a disk is, as one outline:
the hold, which is the whole disk against Joel's line; each class past
the line set for it, the furthest past first; any class held to no line,
apart from those within theirs; the classes inside their lines folded
into one row; and the drive. Each row opens in place, under itself. It
reads and never acts. It is built on the local sites' kit by
[`site.nix`][site], which leaves this note behind.

| File          | What it holds                                               |
| ------------- | ----------------------------------------------------------- |
| `site.ts`     | the page: its watch, its own keys, its folds and its disks  |
| `model.ts`    | the daemon's records read as each disk's account            |
| `kept.ts`     | what the guard keeps beside its count: the days, the store  |
| `read.ts`     | the guards a record's sizes and lists are read through      |
| `words.ts`    | sizes, moments, a row's state, the address's disk, the foot |
| `outline.ts`  | which rows the outline lists, in what order, and each's phrase |
| `drive.ts`    | the drives' days reckoned: a day's writes, the wear, the swap |
| `draw.ts`     | the outline drawn, each row with what it holds under it     |
| `inside.ts`   | what each row opens on: its lines, its facts, its way out   |
| `hold.ts`     | the hold drawn large: the crates stowed, and which are named |
| `marks.ts`    | the marks: the hull, a crate, a meter, a strip of bars      |
| `page.ts`     | the page's parts found, written and fitted to their room    |
| `index.html`  | the page; `site.css` and `rows.css` its styles              |
| `index.md`    | its Markdown twin, with `llms.txt` for a model              |
| `favicon.svg` | its mark, a load line                                       |
| `tests/`      | the reading, the words and the drawing tried, and the page read live |

What any outline does is not the disk's own but the kit's, which `site.ts`
reads. [`outline.ts`][rows] finds a row and marks the one the cursor is on.
[`walk.ts`][walk] holds the cursor and what is open, opens a row in place
while the others step back, and says the keys that walk it; `site.ts` hands
it the disk's own drawing, its folds, and the drawing on a row's line as the
part that steps back.

[rows]: ../../local-sites/kit/outline.ts
[site]: ../../local-sites/site.nix
[walk]: ../../local-sites/kit/walk.ts
