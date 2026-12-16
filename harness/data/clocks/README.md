# Clocks

The package's clocks, paces and bounds, a row a file: the table
`tests/package/runtime/every-clock-has-its-row.test.ts` holds to the
code. The note of the folder above says what a row holds and how its
file is named.

Many entries because each row is a file of its own, so a change that
adds a clock touches only its own file, and git joins two such changes
with nothing to settle. Folders by the code's own would not hold them
to fewer: the library alone keeps hundreds of clocks.
