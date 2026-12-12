# Every Gigabyte, Stowed

Where every gigabyte on this machine's disk is. The page watches the
disk-account daemon's records live over the sites' server, so the disk's
own figures move as the daemon reads them, while its classes are as the
disk guard last counted them, by night. Nothing on it changes anything:
nothing is cleared for being over a line, and `disk-guard account` in a
terminal says the same account.

## How to Read It

- **One sentence for the whole,** under the title: how full the disk is,
  and how many classes are over what they may hold, then the disk against
  the load line and the class furthest past its own.
- **Under the sentence, whether what it shows is live,** with the two
  moments its figures come from: when the disk was read, and when its
  classes were counted, both said again each minute, so a reading from
  before midnight is yesterday's by morning. When the daemon or the
  sites' server can't be reached, it says since when and why, and keeps
  showing how things stood then. On a machine that runs no disk-account
  daemon it says so and draws no disk, and where a daemon it never heard
  isn't answering it says why.
- **Which disk, where it could be mistaken:** the disks the guard
  accounts for, each by its mount and how full it is, on one line under
  the head and over the hold, which scrolls sideways where they outrun
  it. They show where there is more than one, where the one shown isn't
  `/`, where a record couldn't be read, so no other disk passes for `/`,
  and where the page's address asks for one it holds no account of. The
  address names a disk as `#disk=` and its mount, which opens on `/`:
  one the daemon tells nothing of is said so, and one whose record came
  and couldn't be read is said as that.
- **The hold, in section,** under the head: the hull's inside is the
  disk, to scale by area. Each class is a crate, stowed from the keel up
  with the largest lowest, over the filesystem's own records as ballast.
  What a class holds past what it may is piled over a line of its own
  and washed in red lead. The load line painted across the hold is the
  most the disk may have in use and stay healthy, the sea outside stands
  where its use is, and an older mark lower on the hull is the guard's
  own budget.
- **The manifest,** a row a class, the one holding most first: what it
  holds of its own, a gauge of that against what it may hold, and
  whether it is within that or over it, and by how much. A row opens on
  what the class is for, who makes it, what it shares with others and
  how its folders stand, never their names. The filesystem's own
  records, what classes share and what none has counted are rows too,
  so the rows sum to what the disk has in use. A class whose name holds
  a slash is told with no name: it is a row called a class not named,
  judged against no line, and a sentence over the rows says how many
  there are. The classes are as last counted and the disk as read now,
  so once more is cleared than written after a count the rows sum to
  more: the sum under them then says when the classes were counted and
  how much has gone since, and the hold draws its crates only as far as
  the water.
- **The log:** what each drive was written a day over the days kept, and
  how much of its rated life it says is used, a drive said by the
  kernel's name for it where there is more than one; then what memory
  the machine swapped out on the newest day, which is no one drive's.
- **The stores:** what the Nix store holds, what no root keeps, and each
  kind of root that keeps the rest, said by what it's for.

## Keys

| Key    | Does                                              |
| ------ | ------------------------------------------------- |
| j, k   | Step down or up through the manifest              |
| a      | Go to the next class over its line                |
| g, G   | Go to the first or the last row                   |
| Return | Open the row: what its class is for and shares    |
| 1 to 9 | Show another disk, where there is more than one   |
| ?, F1  | The list of keys                                  |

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
`shared_between_classes_bytes` and `uncounted_bytes`; `budgets`, what
the machine holds the disk, each class and each folder to, or null with
`budgets_unread` true; `counted_at` and `read_at`, when
the classes were counted and when the disk was read;
`holders_measured_at`, when the guard last began a whole measure of
what holds the disk, or null, and `holders_owed_since`, since when it
has owed one for a disk short of room, or null where it owes none or
owes one for a clear by hand alone, which date the guard's own status
and nothing the page draws; `quests_unread_long`, whether a quest's
README has been unread, or a folder of quests unlisted, for more than
a day, which the page doesn't draw yet; `count_notes`, how many notes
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
