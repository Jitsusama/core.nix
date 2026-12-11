# The Disk's Page

The disk's page, served at `http://sites.localhost:8484/disk/` and drawn
live from the disk-account daemon's records through the local sites'
`/feed/disk`. It shows where every gigabyte on a disk is: how full the
disk stands against Joel's line, each class by what it holds and what it
may hold, what the drives were written and how worn they are, and what
keeps the Nix store. It reads and never acts. It is built on the local
sites' kit by [`site.nix`][site], which leaves this note behind.

| File         | What it holds                                              |
| ------------ | ---------------------------------------------------------- |
| `site.ts`    | the page: its watch, its keys and what it says             |
| `model.ts`   | the daemon's records read as each disk's account           |
| `kept.ts`    | what the guard keeps beside its count: the days, the store |
| `read.ts`    | the guards a record's sizes and lists are read through     |
| `words.ts`   | sizes, moments and the sentence the page opens on          |
| `hold.ts`    | the hold in section: the crates stowed, and the drawing    |
| `draw.ts`    | the manifest's rows, the log and the stores, as markup     |
| `index.html` | the page; `site.css`, `hold.css`, `manifest.css`, `log.css` and `keys.css` its styles |
| `index.md`   | its Markdown twin, with `llms.txt` for a model             |
| `tests/`     | the reading, the words and the drawing tried, and the page read live |

[site]: ../../local-sites/site.nix
