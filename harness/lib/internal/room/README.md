# Room

A cloud machine's layout, and where its sessions keep the work tool's
trees on one. A room keeps what every session seated on it shares
under one root: a bare repository whose objects its trees borrow,
each repository's checkout under `src` and the trees its sessions cut
under `trees`. Those two folders are this package's own to name; the
root, the bare repository's name, any further folders whose
repositories pi's git accepts there, the opening each cloud
machine's name has and the path under a home by which the trees are
reached are a place's, told in its machines' config.

- **`layout.ts`**: the layout this machine reads, once for each home
  folder: what the home folder's own config tells in the `room` key of
  its `workplace` section (`../workplace/room.ts`), else the one held
  before a config could, with the folders the package names itself
  under the root.
- **`layout-held.ts`**: the layout a test suite has stand where the
  one held before stood, and the one home folder it reads as that
  layout whatever the machine's config tells, kept apart so the
  suite's setup loads nothing a config is read with.
- **`layout-told-before.ts`**: the one layout the package held in its
  own code before a config could tell one, read where a machine's
  config tells none or can't be read, so such a machine is still known
  as a cloud one. It goes whole once every machine's config tells the
  key.
- **`said.ts`**: the layout on one line, for what reports a machine's
  config, with what a told layout or a root that is a link leaves
  unkept on this machine and what to tell instead.
- **`place.ts`**: where a room's sessions cut the work tool's trees
  (a lane's own folder in the room's work folder, or home), the work
  folder every fence on a room keeps read-only, and the folders every
  session there shares, each by the layout handed in, the machine's
  own unless a caller tells another.
- **`repository-homes.ts`**: the folders this machine's settings
  name as homes of repositories, a cloud machine's checkouts first,
  where a checkout of a repository named by its key alone is looked
  for.
- **`lane.ts`**: the folder a spawn names for a session's lane
  under the room's trees, by the session's own id, and whether a
  folder is the one a spawn made for a given session.
- **`strict-fence.ts`**: the fence a pi a spawn starts begins in on
  a room: what the room declares of its strict fence read before
  anything is shared, the fence its node says the hold began in read
  after, a hold that began in any other ended, and the words of each
  refusal, the room first and then the cause.
- **`lane-capture.ts`**: the capture of what is only in a lane's
  folder, read back before it counts: the files outside its `.tmp`
  and, of each repository to six levels, its uncommitted changes as a
  patch and the commits no remote holds as a bundle.
- **`lane-kept.ts`**: a lane's capture as a hypha's record keeps
  it: each file as it was where it is text an attachment may be, and
  as base64 text in parts where not, beside the note that names them
  in order, read back before it counts.
- **`lane-goes.ts`**: taking a lane's folder away once its session's
  work has ended: only the one a spawn made for that session, only
  after its capture is kept in the hypha's record, never from under a
  living session or a tree one holds, and said in the hypha's Journey.
  For the machine's sweep it moves the folder aside whole first, and
  one that holds more than a capture keeps is set aside with a note
  in place of staying.
- **`lane-aside-door.ts`**: the door a repository in a folder set
  aside is held to before any git of the sweep reads it: read as git
  would by its files, and its settings by git's own reading of the
  one file in no repository, open only where they say nothing that
  moves its refs or has git read another folder's files as its own,
  and for a linked tree only where its store names it back. A tree
  linked to a store in the same folder is shut in words of its own,
  which the pass counts apart: no pass reads it, so its folder never
  goes by its days.
- **`lane-aside-disk.ts`**: the room a disk has for what a keep is
  about to write: none from nine tenths full, counted as `df` does.
- **`lane-aside-sums.ts`**: the sums a keep's files are read back
  by: one file by its own, and a folder of files copied as they lay
  by one sum over them all; the bytes such a folder holds, asked
  before anything is written; and the removal of what a keep wrote,
  read-only folders included.
- **`lane-aside-keep.ts`**: the work one repository of such a folder
  holds that no remote has, kept and read back: the commits of every
  ref of its own and every entry of its stash as a bundle whose pack
  git reads whole, its uncommitted changes as a patch kept by its
  sum, the never-added files a history guard moved aside in its git
  folder as files, and of a tree linked to a store elsewhere its
  head, its own refs and its files alone.
- **`lane-aside-work.ts`**: the git work of a folder set aside,
  kept whole before the folder may go: every repository in it found,
  however deep, held to the door and kept in a folder of the sweep's
  own on the same disk with a note of what it holds and how it comes
  back, one keep where nothing moved since the last and none left
  that a pass cut short; the folder kept aside where any part can't
  be kept; and the files outside any repository that go unkept,
  counted.
- **`lane-aside-keep-goes.ts`**: such a keep taken once it is past
  the thirty days nothing takes it for: counted from the day its
  folder went, from the day it was kept where the folder was given
  back, and never before the latest day a keep beside it goes by;
  none while a folder of its name lies aside; named by a mark in
  the keep, in the pass's line and in its hypha's Journey, and
  taken only by a pass a day or more after, once twenty-four
  passes an hour or more apart have found it named, which says
  its path, its bytes and its repositories' heads; of two keeps of
  one name the one by whose day both go is taken last; a keep
  whose note doesn't read stays, as does one whose hypha's record
  can't be told to be kept here or not, or is kept here no more
  since its Journey named the keep, and nothing is removed but a
  keep's own folder.
- **`lane-asked-back.ts`**: the file of who asked for which folder
  back: read, a row added for a session that asks, and a row
  dropped once its folder lies neither in the trees nor where a
  pass moves one.
- **`lane-aside.ts`**: an ended session's folder that holds more
  than a capture keeps, set aside whole on its own disk with a note
  of where it stood and whose it was: its git work kept at the first
  pass that finds none kept, said in its note and its hypha's
  Journey, taken only by that note once its seven quiet days have
  passed and that work is kept afresh, never at the pass that first
  asked for it, its days begun again where
  something stands in it, and given back to where it stood for a
  living session that asks. A folder no record speaks for goes the
  same road from its note on.
- **`lane-missed.ts`**: the folders set aside as ones no record
  spoke for that a living session then asked back, kept in a file
  and said in a line of every pass while the folder stands again:
  the sign that a living session's record was missed. A file there
  that doesn't read is left as it is and said in a line of its own.
- **`lane-unrecorded.ts`**: a folder not known that no record
  speaks for, which no record ever will: set aside whole with a
  note once its newest write, by a walk of the whole folder, is
  over seven days old, it is a real folder of this account's, no
  session's tree is held in it, nothing stands in it and the node
  speaks for no session of it; walked and asked again once it is
  moved and put back where anything was written or stands, its
  note saying it is still to be put back until those readings are
  made, so the pass after one stopped among them puts it back,
  before it reads anything else and only at its own name under
  the trees; said as set aside where it can't be put back, tried
  again at each pass and never gone while its note says so; and
  what a pass keeps of what it read and said of each.
- **`lane-unrecorded-node.ts`**: what the node says of the sessions
  that may be such a folder's own: each a record names with a
  folder under it, and each whose id ends as the folder's name
  does, that the node lists or this machine keeps a log of. One
  that runs, is parked or was carried keeps the folder, as does one
  the node lists as anything but ended, whatever it says of how
  that one stands, and one it says nothing of that a handover on
  this machine marks as carried from it and not come back; a node
  or a handover that wasn't read is thrown.
- **`lanes-here.ts`**: what the sweep reads of the machine itself:
  a folder's bytes, the mounts that lie in one, whether the tree
  records can be read, who they say holds which tree, thrown where
  any of them didn't read or the records changed while they were
  read, the sessions it keeps a log of, thrown where no folder of
  logs stands or one wasn't read whole, and whether a handover
  marks a session as carried from it and not come back.
- **`lanes-listed.ts`**: how a lane's folder is judged from what
  the node and the harness's records say of the sessions that began
  in it (an ended session's, a living one's or not known, never by
  its age), which of those not known no record speaks for, and its
  line in a list.
- **`lanes-named.ts`**: which sessions a machine's records, once
  read whole, name for each folder: by a session's own record, a
  hypha's README, the end of an id and who was given the folder
  back; and the sessions a record names with a folder under one,
  with why a record still speaks for one of them.
- **`lanes-pass.ts`**: one pass of the machine's sweep over every
  lane's folder under a room's trees: the list, the take of an ended
  session's that nobody stands in, the folders set aside, the keep
  of their git work and the take of those whose quiet days have
  passed, the keeps past their days and the rows of who asked a
  folder back, the folders no record speaks for, and the settling
  of what a pass cut short left.
- **`lanes-pass-told.ts`**: the one line that pass says to a
  living session of its own folder, once, and the file of who was
  told.
- **`lanes-pass-unrecorded.ts`**: what that pass does with the
  folders no record speaks for: each said by the first pass that
  finds it due, in a line of its own, and set aside by a pass on a
  later day (UTC) where every pass between found it so, on a pass
  whose node answered; a pass that doesn't find it due forgets the
  saying, as does one stopped before its end, since each forgets
  every saying as it begins, before it reads anything else, and
  keeps again at its end those it holds to, and sets none aside
  where it couldn't take them out; a folder put back where it
  stood has no saying; one that stands down neither makes nor
  forgets one, nor brings back one a whole pass forgot while it
  ran; and one that holds no lock writes nothing of them.
