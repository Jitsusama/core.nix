# The Client: What Is Kept Apart

`connected.rs` makes the connection of an asker whose connect itself
is bounded. `tests/` holds tests of `../client.rs` kept apart from its
`tests` module. Both keep the file that asks a node over its socket
under eight hundred lines.
