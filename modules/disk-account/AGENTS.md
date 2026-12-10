# disk-account

Each disk's account held ready on a socket, as `disk-guard account --json`
says it, so a page watches where a disk's bytes are rather than running
the command. It's a daemon of the shell's interface
([`docs/daemons.md`][daemons]) and nothing else: it counts nothing, walks
nothing and clears nothing.

## What It Serves

- **Where:** `$XDG_RUNTIME_DIR/daemons/disk-account.sock`, held by systemd
  ([`home.nix`][home]). Nothing wants the service at login: the first ask
  at the socket starts it.
- **What:** domain and kind `disk-account`, one record a disk, keyed
  `disk-account:<mount>`, so the laptop's is `disk-account:/`. A record is
  every field of `disk-guard.account/2` unchanged, with `key`, `kind` and
  `read_at`, the wall's seconds as the disk was read.
- **By whose code:** the guard's own (`disk_guard::cli::account_answer`,
  [`../disk-guard/src/cli/accounting.rs`][accounting]), which the command
  answers with too, so the two never say a disk differently. A field
  added to the command's answer is in the record with no change here.
- **Which disks:** each mount named after `serve`, or `/` alone. A folder
  within a mount is refused as usage: a path in a home is never a key.
- **Health:** daemon-serve's own fields, `sources` keyed by each disk's
  path (`answering`, or `not answering` with why; a disk that won't read
  has no record that round), with `read_at`, `looked_at`, `watched` and
  `disks`.

## What It Costs

It reads as much as it's asked ([`src/serve.rs`][serve]):

- Before a get, a list or a watch is answered it reads each disk whole,
  as the command does, though at most once a second however many ask.
- While a watch is open it looks once a minute: one `statvfs` a disk, and
  the time and size of the seven files the answer reads (what the guards
  kept, and the machine's declared classes). It reads whole again only
  where a file moved, or what a disk holds moved a tenth of a GiB from
  the last whole read. A look reads no Btrfs chunk.
- With nobody watching it sleeps and reads nothing.

So what a guard keeps is seen within a minute while watched, not as it's
written; those files move a few times a day, and no inotify watch is
held for them.

## Working on It

- Neither guard serves the account, on purpose: root answers no page, and
  a guard busy clearing holds up none. Keep it so.
- What the account says belongs to the guard. Change a field there, with
  the command's schema, never here.
- The cases ([`src/serve/tests.rs`][tests]) ask over a real socket, each
  with a folder of its own for a disk and a clock it sets, so none waits
  on the wall but the one proving the loop looks by itself.

[accounting]: ../disk-guard/src/cli/accounting.rs
[daemons]: ../../docs/daemons.md
[home]: home.nix
[serve]: src/serve.rs
[tests]: src/serve/tests.rs
