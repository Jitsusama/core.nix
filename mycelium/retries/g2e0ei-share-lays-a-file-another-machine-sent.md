| Loop | Owner | Dials | Waits before this page | Jitter | Budget | A try costs the far end |
|---|---|---|---|---|---|---|
| The share laying a file another machine sent (`staged_write` in `src/share/disk.rs`) | G2E0EI | nothing: the folder the file lands in, on this machine | no retry: asked once a file laid | none: nothing is dialled | one stat of that folder a file laid, beside the file's own write, flush and rename | nothing asked of the other end |
