# A Planted Descriptions Folder

The files `check-descriptions-hold-one-check-a-file`, in `../checks.nix`, reads
as `check-descriptions/`, a few at a time and this note with them:

- `wrapped.nix` holds a sentence over two lines, read back as one.
- `counted.nix` holds a number rather than a sentence, and `stray.txt` isn't a
  description at all, so reading each has to say it's wrong.

`plantings.nix` isn't read as one of them: it holds the folders that check
plants in memory, sound ones the reader must pass and unsound ones it must
each refuse in its own words, and gives every planting judged wrongly.
