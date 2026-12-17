# What the Crate's Sources May Not Hold

One test program, `cargo test --test sources`, whose cases read the
crate's sources alone and call no code of it. `main.rs` holds the
helpers more than one module reads (the walk of `src`, a source read
as far as its tests, a line that is a comment alone struck) and the
cases of those helpers; each other file is a module of it by subject:

- `ats.rs`: where a session's `at` and its name are read, each told
  by its letters, and each file that reads one named with what for.
- `calls.rs`: each call a source names in backticks has its row in
  `../calls.md`, run by a case or owed by its keeper, and `UNRUN`.
- `ended.rs`: where a source's tests module ends, at its own closing
  line and at none a string in its tests holds.
- `heard.rs`: a word another program said is read by the crate's one
  reader of a heard word and never by `serde_json`'s own reader of a
  value: each call of that reader and each derived field typed as a
  value is counted by the file and held to the file's line in
  `../library-readers.txt`, whose counts only fall.
- `holds.rs`: the words said of a hold its node did not answer.
- `leaves.rs`: what each kind of frame bears of a session off its
  machine. Every kind a link has is classed: it bears no word a
  session wrote or read, or it is sent only past a judge whose call
  its named file holds, or it passes none and is a line of
  `../leaves-unjudged.txt`, whose lines only grow fewer.
- `links.rs`: what a link, a dial over ssh and a node's start hold to,
  a device's numbers read off the system's stat, every frame named, and
  each kind named by its own name where a link tallies it.
- `modes.rs`: a test that hands a mode holding a set-id bit to a set
  takes the set's answer, since a build's sandbox refuses the bit:
  none hands one to a function that runs the answer into `expect` or
  `unwrap`. The one file that asks first whether the bit is kept is
  named there with what it asks by and why, a list that only
  shrinks, and a second name comes in only with its reason beside it.
- `old.rs`: the words the crate is letting go, «room» for a machine
  and «seat» for a session, counted in each Rust file's names, its
  strings that hold no space and its path, and held to the file's line
  in `../old-words.txt`, whose lines' sum only falls, but for the
  words `../old-words-kept.txt` keeps for it.
- `opens.rs`: the files a process holds open are read by what the
  kernel says of them, and none is looked at but one named as a
  session's log or one said to be locked as a machine's claim is.
  A harness's folder is asked its owner and mode as opened, and
  by its name only to open it and to say why it didn't open.
- `reads.rs`: no test under `src` reads the source or what is written.
- `said.rs`: a hidden value's bytes reached by name, stderr only
  through the log's writer, the link and the exchange through `said!`.
- `takes.rs`: what a worker socket takes of the command's acts said
  arm by arm, no arm taking whatever is left, and what it doesn't
  take refused before the command asks anything.
- `words.rs`: words written where and as often as listed: those a
  node answers before its store is read, the guarded words, and the
  sentence that has a session load a quest.
