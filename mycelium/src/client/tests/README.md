# The Client's Tests Kept Apart

Each file here is a module of the `tests` module of `../../client.rs`
and shares its helpers.

`made_again.rs` holds the tests of a bounded read and a bounded write
that end well: interrupted inside their bound and made again to their
end, and bytes that go one at a time for longer than the bound, which
go whole where the bound is each write's and are given up on where it
is the whole's.

`bounded.rs` holds the tests of an asker whose connect is bounded: a
listener that takes no connection is given up on, a connect long in
being taken leaves the ask what it didn't spend, and an answer that
never comes is given up on past it. `interrupted.rs` holds those of
such a connect interrupted: made again until it is taken, and given
up on as its bound ends.
