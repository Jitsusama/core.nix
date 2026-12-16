# The Watch's Cases Kept Apart

Each file here is a module of the tests in `../tests.rs` and shares
their helpers.

`abreast.rs` holds which machines a watch says may go at once with
the one it names: those that stood among the ones a reading said
could go together in every line the verdict was held over, in the
order the last line says them; none that a line of the count left
out, until the count begins again; and no such key beside a start
or where one alone may go, as there is where two may.

`in_hand.rs` holds what a watch makes of the heavy runs the machine
it names says it has in hand: one that holds sessions is said to
empty only once it has said none for the whole count, a run or no
count of them begins the count again, a look short of readings that
says a run isn't passed over, and one with no session that says a
run isn't said to stop.

`passed_over.rs` holds which lines a watch passes over without
beginning its count again: one it holds nothing of only for being
short of readings of the machines weighed, as when one of them read
stale for a look, while the line's own minute says one fewer of the
machine held; seven together at the most; each still a line read
and a line of those that may go abreast; and that a line holding
nothing for any other reason begins the count again.
