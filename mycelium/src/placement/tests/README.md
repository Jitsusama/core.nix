# Cases of Where Work Goes

Cases of `../../placement.rs` kept apart from its own `mod tests` for
its length, each a module of it:

- `kits_with_space.rs`: the newest kit goes first only among machines
  with space, a quarter of their processors and of their memory spare
  and fewer unshown starts than a machine to fill may carry; one
  without is passed for an older kit's machine that has it, by a
  start and by cloud work alike, and is weighed as one naming no kit,
  a refused kit last still; where none has space, as where each is
  past a limit of its queue's, the start goes by headroom; and a
  machine that is none to fill is weighed by the kits of the machines
  with space, or as a kit unheard where it has none itself.
- `lends.rs`: a machine that declares the share of its cores it lends
  to runs while it holds sessions is ranked, for a run that names
  cores, as lending that share of them, rounded down, while a session
  runs there; one that says no share, holds no session or lends all is
  ranked as lending all; a run that needs cores is never refused for
  the cores kept, and a run sent is counted by the same rule.
- `taken.rs`: a machine that costs money has taken the cores it
  measures busy and those its runs waiting said, whatever its runs
  running said, and one at the least while a run is in hand; at half
  its cores busy it has none free for a run, and at five sixths none
  for a run of one core; a run waiting there shuts out every run of
  more than one core; a run placed there counts what it asked until
  its use shows; and one that costs nothing has no such line.
  `taken/asked.rs` holds where it is counted by what its runs said
  still: lent whole, given a share of its host's cores, or measuring
  nothing.
- `emptied.rs`: work asked on a cloud machine that is being emptied
  goes to another cloud machine and to no machine of the person's
  own; it stays on that worker where it says it tolerates the
  emptying or the worker only would rather not, and is sent to no
  other where the worker costs nothing or refuses by a key of its
  own; and work that names a worker itself is held to none. Work
  that needs a machine of the person's own by name goes nowhere, but
  for the machine that made its worker, which it goes to; one that
  would only rather that machine stays on the worker.
- `disks.rs`: a machine's work disk 63 hundredths used, or with
  under 150 GiB free, would rather not take work, by the key a home's
  disk filling goes by and at its whole weight, so the machine goes
  after one that reads under and takes the work still where it is
  alone; at 70 hundredths used it takes no new work, by the key a
  home's disk critically full goes by, which work that frees it
  tolerates; and where every machine's work disk is so, work that may
  wait is refused at once, each refusal saying the disk, and a
  machine is made of an offer that takes it.
- `disks_as_before.rs`: a work disk that reads under both of its
  lines lays nothing on its machine, to the byte; a machine that says
  no work disk is ranked as it was; and where a machine's disk guard
  lays a key, each key is laid once, in the guard's words, whatever
  its work disk reads.
- `judged.rs`: what the placements log keeps of how each machine was
  judged: no list of preferences met where the work prefers nothing,
  a line kept before the list was reads by its count, and work
  that prefers keeps which preferences each machine met, in the
  order they weigh.
- `heard.rs`: a declared fence is taken by the crate's one reader of
  a heard word: one that can't be read at all, or one keyed by the
  name the library's reader of a value keeps to itself, declares no
  fence, and the work that holds it is read.
