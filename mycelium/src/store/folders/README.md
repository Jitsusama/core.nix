# The Folders Store, by Part

What `../folders.rs` keeps apart from itself, each a module of it:

- `asked.rs`: a message asked for by its id. One the listing kept
  of the messages names nowhere, sent no earlier than that was
  listed from, is answered as not here with no folder opened, while
  the store's watch stands and the listing does, where `messages/`
  was this account's alone when last opened and no copy kept while
  it was closed stands. Every other ask opens the folder and reads
  the message's file, or its copy. Its cases are in
  `tests/asked.rs`.
- `cases.rs`: what the store asks of the crate's own cases on every
  machine, where one machine's read alone would refuse them: a case
  that asks for the store's changes runs in a runtime, which a Mac's
  read needs and a Linux's, the gate's, would let by. In a node's
  build it does nothing.
- `gone.rs`: the sessions another machine ran whose presence was let
  go here, kept a week beside the claims, so one that ended there is
  still known by who ran it. They are kept between asks as the
  machine rows are, so an ask opens only the files that moved, each
  presence as its text and not as the values it reads as, which
  took seven times the text. A
  session let go is laid at the end of its machine's file, which
  is written whole only now and then (`gone/written.rs`), so what
  a let-go writes doesn't grow with the sessions kept; its cases
  are under `gone/tests/`.
- `heard.rs`: the messages' copies as the store's watch hears them.
  A watch made where `messages/` opens closed hears the folder that
  keeps its copies too, and each event it tells brings the names
  kept of them up to it (`../folder/copied.rs`), so a listing of the
  messages and the judging of one by which names a copy is kept of
  list the copies' folder once, not at every ask. Its cases are in
  `tests/copied.rs`.
- `held.rs`: the record of what was held back from a machine, read
  and written: the hour's file and the file of what is older. A file
  of what is older that can't be read is said by its name and takes
  none of the hour with it; a record whose hour's messages can't be
  listed is said, answers what could be, and is written over by no
  keep until one has read it.
- `held_pair.rs`: that record and what is older beside it, as a
  store that writes what moved in its claims together keeps the
  two: left in memory by a keep, and at each write-out said by what
  moved since the whole this store wrote, or written whole where
  that can't be said, what is older first. Both are written whole
  as the machine's claim is taken and as it is let go. A whole is
  written only where the record doesn't lie so.
- `lagged.rs`: what a far session's machine last said of it that its
  file doesn't hold yet. A word that moved only its `at` and what it
  says of its run and of the work it shows is held in memory, read
  in the file's place and the file touched; the file is written
  whole as any other word moves, as its state moves to parked or
  from it, and once it has been five minutes behind, at its
  machine's next word or its link's next keep. The
  one list of the words that may stand behind is here. Its cases are
  in `tests/lagged.rs`.
- `laid.rs`: messages where another account may write in `messages/`.
  What the node's account put is read from its own copy; a file with
  no copy is judged once, taken by a message's mark where it is the
  account's own and, another account's, only as a session held here
  that says no more than a worker's session may. What is refused is
  remembered up to a bound, and the copies go with their messages.
  Its own parts are in `laid/`, whose note says each.
- `leaves.rs`: the answer the node's judge of what leaves a machine
  gave for a message, kept in memory and in no file, and told to
  every reader of the store's changes as the message's own file
  changing is, so a link that held the message here reads it again.
- `links.rs`: how each machine's links fared, read from the claims
  folder: when each ended, from the machine's `.ended` file, and when
  the refusal its `.refused` file keeps was written, which is the
  time, in whole seconds dropped downward, of the file a why is
  read from, and none of a file no why is read from.
- `listed.rs`: the one listing of `messages/` that the links share
  while the store's watch stands. The watch adds each message it
  tells of and the store each it writes, so it names a new message as
  soon as the disk would; it is read from the disk again half a
  minute on, and dropped whole where a message leaves the top, a
  day's folder is moved or gone, a tidy ran or the watch may have
  missed something. With no watch standing nothing is kept. It
  vouches too that a message it names nowhere isn't here
  (`asked.rs`). It holds what keeps the names of the messages'
  copies, which outlast a listing dropped (`heard.rs`).
- `marked.rs`: the machines the store answers, which are what the
  machine rows say with the marks its node laid on each. A row is
  judged where it lies kept, by the node's word that its machine
  left as that word stands, so only a row that is answered is copied
  and marked: the rows of machines that left are copied for nobody
  who asks for those that stay. An asker that names the machines it
  asks of has those rows alone read.
- `measured.rs`: a machine's record written, and taken away. A
  store that writes what moved in its claims together writes it
  whole only where something moved that hadn't when it was last
  written whole, and says what moved then alone, since that whole.
  No key is named as one that moves.
- `moved.rs`: a look at the presence folder that reads only what
  moved. Each write of the store's and each event of its watch names
  its file, whoever wrote it, and a look takes the names and looks at
  those files alone, with each the look before left unread; a staged
  name names nothing, and a file gone lets go what was kept of it.
  A closed folder is read from this account's copies, so a watch
  made where it opens closed hears their folder too, and a file is
  told at the stamp a look reads it by, its copy's where one stands.
  The folder is listed whole only at the first look, while no watch
  stands or the folder is closed and no watch hears its copies, once
  a watch began, ended, failed, overflowed, told of the folder or
  its copies' folder itself or named nothing, once the folder turns
  closed or open, beside a whole listing under way, after one that
  failed, and a minute after the last. A file that minute's listing finds moved, which no watch
  names at the stamp found by the next whole listing, is counted, and
  the log says the first, the tenth and each ten times as many. Looks
  beside each other are numbered, and the later look's word of a file
  stands; a look by name looks too at the files a look under way
  beside it took. Its cases are in `tests/moved.rs` and the files
  of `tests/moved/`.
- `once.rs`: a record of the presence or the leases folder told to
  the store's readers once each time it changes. A watch tells of a
  whole write's rename twice, so the store's watch keeps the stamp
  it last told each record at and tells of one only at another; one
  gone is told and let go, and a watch that may have missed a
  change lets go of them all. Its cases are in
  `tests/moved/whole.rs`.
- `owners.rs`: whose process each of this machine's sessions is,
  handed to the watch of processes' ends by the look that parses
  its presence anew, while the store's watch stands. The watch
  opens no folder and reads no file for an event; it reads every
  presence for its process only as it begins and once it may have
  missed a change. Its cases are in `tests/moved/owned.rs` and
  `tests/moved/whole.rs`.
- `plain.rs`: the plain files of a folder that are read by their
  path, and the names a folder holds: how a file is opened, and what
  each file and each folder last held, kept between asks by its
  stamp as a row is. A machine's marks, the asks for its claim, its
  endings, its tally, the carries it told and the names a way in
  keeps are read so, and the claims folder is listed so for its
  ways; the share reads who was given what by the same keeping. A
  file longer than a bound is never kept, and a bound on how many
  are kept empties the keeping. Its cases are under `plain/tests/`.
- `rows.rs`: the machine rows of the claims folder, kept between asks.
  The names are listed again only where the folder's stamp moved, and
  a row is opened again only where its file's did; either is read
  again where it was read too soon after a change to be sure of. Rows
  asked for by their files' names are read with no listing and
  nothing asked of the rest. The node's marks are laid on what is
  answered, never on what is kept.
  The files of another ending are kept by the same reading, each
  ending by a keeping of its own: the sessions gone are kept so.
  Its cases are in `rows/tests.rs`.
- `together.rs`: what moved in the claims folder since each record
  there was written whole, held by the node's own store and written
  out in one file, `moved.since`, once the oldest of it has
  stood unwritten 60 seconds, and never where nothing moved. Every
  reader lays what the file says of a record over the whole it
  follows; the node writes a machine's records whole, and says
  nothing more of them, as its claim is taken and as it is let
  go. `together/` holds what it keeps apart from itself: a claim
  let go, which leaves the file to its turn, and the file as it
  lies on the disk, where a write lays what moved since the write
  before at its end and a reader reads on from where it stood. The
  file is held to no length of its own but twice what it says:
  what it says of a record of what is held back is held to 16 KiB
  or four times that record, whichever is more, and of what is
  older beside it to 16 KiB, past which each is written whole, and
  a record said in less lies as it was however long the file is.
- `vouched.rs`: a far session's file given a new time, as a link's
  keep gives each it carried every minute and a far word that goes
  unwritten gives its own, and not opened again for it. Where this
  store gave the time and the file stands at the stamp the last
  look kept it at, what is kept moves to its new time, the watch's
  word of that time moves no generation, and the keep asks what is
  kept which machine carries the session. Where another process
  gave it, as the end of a link another machine dialled does, the
  watch hears of a file given both its times by a word the system
  says of no write, which the store's watch alone asks a Linux for
  (`moved.rs`), and the file stands as it was read at the stamp
  found, until a word that may be of what it holds is heard or may
  have been missed. Any other file given a time is told as
  a write is and read by the next look, as is each where no watch
  stands. Known wrong: a Mac's store asks for no such word, so a
  file an end apart kept there is read back as before. Its cases
  are in `tests/moved/retimed.rs`,
  `tests/moved/opened.rs` and `tests/moved/apart.rs`.
- `tests/`: the cases of `../folders.rs` kept apart from it, whose
  own note says each file.
