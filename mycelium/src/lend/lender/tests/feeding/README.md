# The Feeds' Tests, by Area

The tests of the tokens fed beside a lend past those in
`../feeding.rs`, one file to an area, each a module of `feeding.rs`
that shares its helpers:

- `every.rs`: a feed's `every_s` beside a token that says its own
  `exp`. One whose end runs short is minted again, though its feed
  says a longer while; one whose feed's `every_s` has passed since
  its mint is minted again, though its `exp` is far off, whenever
  the file came to say so; and a mint that fails then keeps the
  token held and waits as any failed mint does. An `every_s` raised
  later counts from the mint by what the file says now; a clock set
  back mints nothing and health says nothing of it; and a feed that
  says no `every_s` has health say nothing of a failed mint while
  its token stands long. One that says `every_s` has health say the
  first mint that fails, with how long the token held stands, till
  a mint stands.
- `run_out.rs`: a token held that runs out with none minted in its
  place. The log says its end once, however often it is asked for,
  with why: the mint that failed, or the file that isn't taken, as
  health says it. A token that stands a second more is not said,
  and one minted after an end is said in its turn when it runs
  out.
