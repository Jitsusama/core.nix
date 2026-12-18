# Every Gigabyte, Stowed

Where every gigabyte on this machine's disk is. The page watches the
disk-account daemon's records live over the sites' server, so the disk's
own figures move as the daemon reads them, while its classes are as the
disk guard last counted them, by night. Nothing on it changes anything:
nothing is cleared for being over a line, and `disk-guard account` in a
terminal says the same account.

## How to Read It

- **One outline.** A row is its drawing, its name, one phrase and one
  figure. Gold means one thing on every drawing and every word: past a
  line.
- **The hold is the first row,** the whole disk: the hull as full as the
  disk is, the ring on its side where your line is, how full it is and
  how far under or past that line. Opened, it is the disk drawn to one
  scale: the hull is the disk, each class a crate in it, the largest
  along the keel, what a crate holds past its own line gold at its top,
  your line dashed across it and the open water above. A crate is named
  where its name fits, and no word stands over the hull's rail. Under it:
  what is open, how far the disk is from your line, how Btrfs itself
  counts it, when the disk was read and its classes counted, the disk's
  whole size, the guard's own budget and how far the disk is past it, the
  disk's own lines, since when it has been past your line and since when
  past the budget, each as far as the days kept say, and the way to your
  machines. The classes are as last counted and the disk as read now, so once more is
  cleared than written after a count the hold says what has gone since,
  and draws its crates only as far as the water. Once the count has
  missed a night, a sentence under the outline says how many nights old
  it is.
- **Then each class past its line,** the furthest past first: its crate
  as large as what it holds, a tick at its line, gold for what is past
  it, and by how much. A class within its own line with a folder past
  the line its folders are held to follows them. Opened, a class says how
  far past as a meter with its line ticked, its folders as bars to one
  scale with the largest's size, who makes it, what it holds, what it
  shares and what it may hold. The daemon tells no folder's name, so a
  folder is a size and never a name. No more than thirty folders are
  drawn, the largest, and the rest are said by how many they are and what
  they hold together.
- **A class held to no line** is within none, so it is never counted or
  listed among those within theirs. Up to three such stand after the rows
  past a line as rows of their own, a size smaller, each its cargo with
  no box round it, saying no line set. More than three stand behind one
  row, Held to no line, which opens as the next does. Where no class is
  within a line, what classes share and what none has counted stand
  before these if they are held to one. Where what the
  machine holds the disk to couldn't be read, every class is held to a
  line the page can't see: each says not judged, never that no line is
  set, the row they stand behind is Not judged, and a sentence under the
  outline says so. A class whose name holds a slash is told with no name
  and no line: it is a row called a class not named, among these, and a
  sentence under the outline says how many there are. The guard's check
  of its config refuses such a name as a machine is built, so the row
  shows only for a count a guard from before that check kept.
- **Within their lines** is one row for every class held to a line and
  inside it, with the lines beside the classes: the filesystem's own
  records, what classes share and what none has counted, each saying how
  it stands, so the rows sum to what the disk has in use. Opened, they
  are rows at the same level, a size smaller, the largest first and nine
  listed before the rest fold again, each a small crate filled as far as
  its line. Each opens as a class does. The swap files' adds the fullest
  its swap was each day kept. A disk with no class within a line has no
  such row.
- **The Nix store,** among them while it is within its line, opens on what
  keeps it: what no root keeps first, then each kind of root with what it
  alone keeps and how many roots it is, then the store's own figures.
  Past its line it is a row among those past theirs, and opens first on
  how far past, as every class does, with what it may hold among its
  figures.
- **The drive is the last row:** what it was written a day and how much
  of its rated life it says is used. Opened: what it was written each day
  kept as bars, its rated life as a meter, what memory the machine
  swapped out on the newest day, which is no one drive's, and what it
  was written in all. Each drive is said by the kernel's name for it
  where there is more than one. A drive whose one day kept is still being
  written says that day's writes as that day's, its bar hollow, and no
  figure for a day.
- **Which disk, where it could be mistaken:** the disks the guard
  accounts for, each by its mount, how full it is and the digit that
  shows it, as words on one line between the head and the outline, which
  scrolls sideways where they outrun it. They show where there is more
  than one, where the one shown isn't `/`, where a record couldn't be
  read, so no other disk passes for `/`, and where the page's address
  asks for one it holds no account of. The address names a disk as
  `#disk=` and its mount, which opens on `/`: one the daemon tells
  nothing of is said so, and one whose record came and couldn't be read
  is said as that, never drawn empty.
- **At the foot, whether what it shows is live.** When the daemon or the
  sites' server can't be reached, it says since when and why, and the
  page keeps showing how things stood then. Where its daemon's socket
  isn't there the page says so where the outline would stand, with what
  that means on a machine without the daemon and on one with it, and
  draws no disk, and where a daemon it never heard isn't answering it
  says why. Where the daemon tells of a disk only in a record the page
  can't read, it says it couldn't read the disk's account, and the foot
  names the record. With no disk drawn, the keys that walk the outline
  do nothing.

## Keys

| Key       | Does                                                |
| --------- | --------------------------------------------------- |
| j, k      | Step to the next or the last row                    |
| a         | Go to the next class over its line                  |
| g, G      | Go to the first or the last row                     |
| Return    | Open the row in place, or shut it; unfold a fold    |
| -, Escape | Step out: shut what is open                         |
| m         | Go from the hold, once open, to your machines       |
| 1 to 9    | Show another disk, where there is more than one     |
| ?, F1     | The list of keys                                    |

## What the Data Holds

The daemon serves one `disk-account` record for each disk the guard
accounts for, keyed `disk-account:<its mount>`, in the shape of
`disk-guard account --json` less every path but the mount its key names,
every class's roots and each folder's and root's own name, with any word
that holds a slash told as nothing. Each has `size_bytes`, `free_bytes` and
`used_bytes`; `lines`, the disk's own lines; `btrfs`, what each kind of
chunk stores and holds empty, or null off Btrfs, which the guard never
counts by class; `classes`, each with its name, the bytes only it holds
and those it shares, who makes it, what it's for and what each of its
folders holds; `divided_bytes`, what the classes divide, with
`shared_between_classes_bytes` and `uncounted_bytes`;
`kept_unread_bytes`, what the disk keeps that no file reads, of runs
held whole for the parts of them still read, said of each class and
each folder too and left out by a count from before a guard read it,
which the page doesn't draw yet; `budgets`, what
the machine holds the disk, each class and each folder to, or null with
`budgets_unread` true; `counted_at` and `read_at`, when
the classes were counted and when the disk was read;
`holders_measured_at`, when the guard last began a whole measure of
what holds the disk, or null, and `holders_owed_since`, since when it
has owed one for a disk short of room, or null where it owes none or
owes one for a clear by hand alone, which date the guard's own status
and nothing the page draws; `quests_unread_long`, whether a hypha's
README has been unread, or a folder of hyphae unlisted, for more than
a day, which the page doesn't draw yet; `chunks_short`, the word of a
night's balance that ended with the disk short of room in no chunk,
as the night read it and not as the disk is now, or null where none
is kept of this disk or the machine's config couldn't say where one
is, which the page doesn't draw yet either; `count_notes`, how many notes
the count had; `swap_files`, each swap file's size and what
of it is in use, which the page draws nothing from; `swap_peaks` and
`written`, by the day, each drive under the kernel's name for it; and
`store`, what keeps the Nix store, each kind by its name. The feed
decides a record by the fields at its top: it passes those the page
reads, each whole, and holds the others back. What is inside a field
it passes is as the daemon tells it, which is more than the page reads
and never a path or a folder's name. What the notes say, and why
budgets went unread,
`disk-guard account` says in a terminal.
