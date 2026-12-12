# Cases of What a Machine Declares

Cases of `../../declared.rs` kept apart from its own `mod tests` for
its length, each a module of it:

- `on_no_pipe.rs`: a machine's declaring is read from a plain file
  alone: a pipe laid in its place declares nothing and is never waited
  on, a file that isn't there says nothing, as a link that leads
  nowhere does, and one a link leads to is read.
