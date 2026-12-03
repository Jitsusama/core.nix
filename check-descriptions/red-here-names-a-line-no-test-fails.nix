''
  red-here mutates only the lines a change touches since its merge-base, in a crate or a workspace
  member, and names each mutant no test fails, with its file and line, and none a test pins; it
  leaves every binary's main alone and the checkout as it found it, refuses a checkout with changes
  or stray files, an unknown commit and a crate that isn't one, says a crate whose tests fail judged
  nothing, stops when a crate's tests change a file, and passes a change with no Rust
''
