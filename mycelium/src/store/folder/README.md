# A Folder's Parts

What `../folder.rs` holds past a folder opened and read without following
a link, one file to a part, each a module of it:

- `closed.rs`: a folder other accounts may write in, closed by a folder
  of this account's alone. Each file this account writes there is
  written with a copy in its own folder and read back from the copy,
  and a file with no copy is read only where it is this account's and
  bears the mark of its kind.
