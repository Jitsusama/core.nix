# Room Library Tests

The tests of `lib/internal/room`: a cloud machine's layout as a
machine reads it, and where its sessions keep the work tool's trees.

- **`layout.test.ts`**: the layout is what the home folder's own
  config tells, the one held before where it tells none or can't be
  read, the one a suite holds in that one's place, and read once for
  a home folder.
- **`layout-told-before.test.ts`**: the layout held before a config
  could tell one, written out, and in the shape a config may tell. It
  goes with the file it pins.
- **`said.test.ts`**: the layout's line in a config's report, over
  real folders: what a told layout that takes the fences' hold off a
  machine's work folder is told, and a root that is a link.
- **`place.test.ts`**: where a lane's trees go on a room and off one,
  when they fall back to its home, and the folders a room's sessions
  share, on a room whose layout the cases tell themselves.
- **`lane.test.ts`**: which folder a spawn made for a session, told
  by the session's own id, and that one of another shape, another
  session's or one lying elsewhere is never read as it.
- **`lane-capture.test.ts`**: what a capture of a lane's folder
  holds, how it reads back, and what keeps it from being made.
- **`lane-kept.test.ts`**: a capture kept in a hypha's record, its
  text as it was and the rest as text that decodes to it, within what
  an attachment may be, so the record still seals.
- **`lane-goes.test.ts`**: a lane's folder goes at its session's
  end only once its capture is kept, and stays, said with why, where
  a session stands in it, a tree is held in it or the capture fails.
  And the same folder moved aside whole before its capture, as the
  machine's sweep has it: put back whole where anything keeps it, a
  link swapped in for it among that, and a stay its caller says
  itself.
  And one that holds more than a capture keeps, set aside whole with
  its note where its caller names a place for such.
- **`lane-aside-door.test.ts`**: the door before a git reads a
  repository in a folder set aside: open for a clone and a linked
  tree as git makes them, shut by an extension that moves its refs,
  a commondir, settings that have git read another folder's files, a
  store that doesn't name the tree back or moved aside with it, and
  a reading that fails.
- **`lane-aside-disk.test.ts`**: the room a disk has for what a keep
  would write: there under nine tenths full, counted as `df` does.
- **`lane-aside-work.test.ts`**: the git work of a folder set aside
  kept before it may go, with real git: a commit under any ref of
  its own, every entry of a stash, an uncommitted change, an edit no
  status shows, files a history guard moved aside and a repository
  with no commit kept and brought back in a fresh clone, a linked
  tree kept of its head and its own refs alone, one keep where
  nothing moved, none left that a pass cut short, and the folder
  kept aside, nothing left of the keep, where the door is shut, a
  git fails, a bundle is cut or written over, or the disk has no
  room for what a keep would write.
- **`lane-aside-work-unseen.test.ts`**: what such a keep would pass
  over unseen or handle wrongly, with real git: a file its index
  says to skip, a submodule's store with no files, an environment
  that names another repository, files moved aside that are a link,
  past the bound or under a read-only folder, the disk asked for a
  bundle's files twice over, a keep before whose copy of the moved
  files changed, and a folder beside the keeps that is no keep.
- **`lane-aside.test.ts`**: a folder set aside whole with its note:
  waiting until its machine's passes have counted seven quiet days,
  never due by its own age or by the clock alone, taken only by its note, its days begun again where
  something stands in it, and given back to where it stood for a
  living session alone; and its git work kept before it goes, said
  in its note and its hypha's Journey, or the folder kept aside.
- **`lanes-listed.test.ts`**: a lane's folder judged an ended
  session's, a living one's or not known by what the node and the
  harness's records say of its sessions, its line in a list, and
  which of those not known no record speaks for: never one a record
  says lives, a hypha not sealed names, or whose records weren't
  read whole.
- **`lanes-pass.test.ts`**: the sweep's pass over a room's lanes:
  every one listed, an ended session's taken after its capture, a
  living session's left and said to it once, one not known left
  however old, and what a pass cut short left, settled.
- **`lanes-pass-aside.test.ts`**: at that pass, a folder that holds
  more than a capture keeps: set aside, listed, its git work kept at
  the first pass that finds none kept, taken once its quiet days
  have passed and never at the pass that first asked for its git
  work, and counted where that work can't be kept.
- **`lane-aside-keep-goes.test.ts`**: a keep of that work taken
  once past its thirty days, over real keeps of real repositories:
  by the day its folder went, the day it was kept where the folder
  was given back, or the latest day a keep beside it goes by; named
  at one pass and taken by a later one, two of one name at one
  pass; never taken while a folder of its name lies aside or where
  a note fails; a removal that fails said, with what lies there
  still, and tried no further; and what is no keep's own folder
  never removed.
- **`lane-aside-keep-named.test.ts`**: the day such a keep stands
  named before it goes: never taken with no mark a day old, nor
  before twenty-four passes an hour or more apart are counted;
  the mark that names it, which earns no more passes than its own
  times allow; and its hypha's Journey, without whose line, or
  where its record can't be told to be kept here or is kept here
  no more, the keep stays.
- **`lane-asked-back.test.ts`**: the file of who asked for which
  folder back: a row added for a session that asks, and dropped
  only once its folder lies nowhere a pass keeps one.
- **`lanes-pass-kept.test.ts`**: at that pass, the keeps and those
  rows judged once after its folders and said in its line, and
  never by a pass that stands down or wrote no list.
- **`lane-missed.test.ts`**: a folder set aside as one no record
  spoke for that a session asked back: kept after the rows already
  there, said while it stands and never once it has gone, and a
  file that doesn't read left as it is and said in a line.
- **`lane-unrecorded.test.ts`**: a folder no record speaks for,
  by itself: its newest write over real files, through no link and
  never whole where the walk was cut short; which folder may be set
  aside and what each failed reading keeps; the move undone where
  something came to stand or was written in it, its note saying it
  is still to be put back until its readings are made, and said as
  set aside where it can't be undone; and what a pass keeps of what
  it read and said.
- **`lane-unrecorded-owed.test.ts`**: such a folder lying aside
  with a note that says it is still to be put back: put back by
  the pass after one stopped between its move and its readings,
  whatever that pass can read of the machine, with no saying kept
  of it; left aside where its note says it stood anywhere but at
  its own name under the trees, or by a pass that stands down,
  and never gone, its quiet days begun again, while a folder lies
  at its name, as one whose readings were made never is either.
- **`lane-unrecorded-node.test.ts`**: the node asked of such a
  folder: which sessions it is asked of, those a record names for
  it and those this machine keeps a log of among them, which
  standings keep the folder, one it lists as anything but ended
  whatever it says of that one, one it says nothing of that a
  handover marks as carried from here, and every failed asking
  thrown.
- **`lanes-here.test.ts`**: a mount lying in a folder, tree records
  that can't be read, who they say holds which tree and the throw
  where one didn't read or they changed while they were read, the
  sessions a machine keeps a log of in either store and two
  folders down, thrown where none stands or one wasn't read whole,
  a session a handover marks as carried from the machine and not
  come back, and a folder's bytes counted for a while.
- **`lanes-pass-sayings.test.ts`**: that a pass said such a folder
  would be set aside, kept beside the list: forgotten as the next
  pass begins, before it reads its sessions, and kept again at its
  end, so the pass after one stopped before its end says it anew;
  none set aside by a pass that couldn't take the sayings out;
  forgotten by a pass that stands down and finds somebody in the
  folder or wrote no list; and the file left as it is by a pass
  that holds no lock, one a whole pass forgets beside it
  included.
- **`lanes-pass-unrecorded.test.ts`**: at that pass, a folder no
  record speaks for: only said by the first pass that finds it
  unwritten seven days, set aside whole with its note by a pass on
  a later day, said anew after any pass that didn't find it so,
  and kept where a session of it lives or a record or the node
  speaks for it, something was written inside seven days, the
  node, the age or who stands in it went unread, or the pass
  stands down or has run past its minutes.
- **`support/`**: the room, the pass and the keeps these share.
