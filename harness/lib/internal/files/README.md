# Files

Reading files once and keeping their parse until they change, so a
reader asked often reads only what moved; where a file tool's path
points; moving a file whole across volumes; and removing a tree
without being led out of it.

## Files

- **`errno.ts`**: what a failed read says of its path, nothing
  there, a fault of the moment, or something wrong with that path, so
  the readers of one folder keep or move on by one rule.
- **`file-reads.ts`**: what each file in a folder said when the
  process last read it, asked again only once the file changes, so a
  ledger asked at every conversation's start reads only what moved.
- **`folder-mirror.ts`**: a folder's files and their parses, kept for a
  host's synchronous readers and read again off the thread while asked,
  a file at a time as its watch names one, so a stalled disk holds none
  of its conversations; fed instead by what already follows the folder
  once for every process, where its kind names one, as presence names
  the mycelium node.
- **`folder-reads.ts`**: the one read as asked of each folder of a
  kind's files, for every reader of it in a process with one
  conversation, so readers made where one is wanted share each file's
  parse and not each parse them all, as three of presence did before
  a session's first answer.
- **`mirrored-files.ts`**: a kind of file a folder's mirror keeps:
  its ending, how one is parsed, what feeds it, whether its writers
  only ever lay one whole, so a reader answers a touched one unread,
  and what its parse goes by besides its text.
- **`mirrors-running.ts`**: the folder mirrors running in the process,
  whichever copy of the mirror's module made each, put down together
  at a session's end.
- **`kept-aside.ts`**: a file's content copied, mode 0600, into its
  session's own state folder before a write replaces it unread, for
  `unread-write-interceptor`; a session keeps its newest 32, and a
  folder untouched for 14 days goes.
- **`least-used.ts`**: the pass that keeps a cache of compiled code
  bounded, by a rule the cache gives it: what nothing read or wrote
  for the rule's time goes, then the least lately used past the
  rule's most, sparing what was used within its spare; only plain
  files the rule names, in the folder and, where the rule says so,
  the folders one level down, each of which goes once nothing is
  left in it. It follows and removes no link, holds the folder so one
  pass runs at a time (unheld only where the file system has no room
  for the hold, when the pass is most owed), stamps what it took and
  left, and says it in one line. The temporary folder's cache and the runtime folder's go
  by it (`fence/temp-code-aging.ts`, `fence/compile-cache-sweep.ts`).

- **`listed-paths.ts`**: the paths of a folder's files of one
  ending, each joined once and answered as the string it was while
  its file stays listed, and a listing's files by path with what is
  kept of a file no longer listed let go, for a folder read as asked.
- **`move-file.ts`**: a file or a link moved whole, by rename, or by a
  copy renamed in beside its new place where a rename can't cross, as
  from outside a btrfs subvolume into it, so a carry's staging reaches a
  hypha's scratch.
- **`pass.ts`**: how much one pass that takes old things off the
  disk may take before it stops, 20,000 entries or 256 MiB, and when
  the next may begin: an hour after one that stopped full or never
  said it ended; with the stamp that says so across processes and
  the one pass under way that says so inside one.
- **`pass-said.ts`**: one line for a journal saying what each
  store's last bounded pass took, read from its stamp alone: when it
  began, how long it ran, its counts and whether it stopped full. Only
  numbers are said from a stamp, which any process of the account can
  write, each under words the caller gives for a count it names; the
  stamp is opened once, following no link and waiting on no pipe, and
  read no further than a pass writes (`readStamp` in `pass.ts`).
- **`recursive-delete.grit`**: the Biome rule that sends every
  recursive delete outside the tests through `remove-tree.ts`, since
  Node's own walk follows a link swapped in mid-walk.
- **`remove-tree.ts`**: removing a folder and all in it through the
  system's own `rm`, taken only from where root alone puts one, which
  walks by descriptor; a file, a link or an empty folder needs no `rm`.
- **`reread.ts`**: what a file read again keeps of what it read as
  before: all of it where its text is the same, as a file whose time
  alone moved, so its parse is neither made again nor let go.
- **`settled-read.ts`**: a file's parse kept by its stamp only once
  the file has stood two seconds unwritten, for the person's looks,
  which may be written in place and which nothing writes again by a
  clock, so a write in the same tick of the disk's clock as the last
  is never passed over for good.
- **`stamped-read.ts`**: a file's parse kept while its inode, mtime
  and size say it is the same file, read on the thread or off it, for
  the mesh's presence listings, and the stamp that says so, which the
  unread-write guard keeps too; a read is handed what the file read
  as before its stamp moved, and a file only ever laid whole that is
  the one it was, by its inode, birth and size, is not read at all.
- **`swept-daily.ts`**: a folder of one file a session swept of the
  files nothing wrote to for a stretch, once in a while for the
  machine by a stamp in it, for a session's kept wants and the rows
  it holds for its person's word.
- **`tool-path.ts`**: the file a read, write or edit names, as pi's
  file tools read its path, for the interceptors that look first.
- **`unread-write.ts`**: whether a write would replace a file its
  conversation never saw whole, and whether a write or an edit left
  the file as it said, for `unread-write-interceptor`.
