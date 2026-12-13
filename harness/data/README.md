# Data

What the package keeps as data, for its own code and for programs
outside it to read from the install, so the two can't drift.

- `fence-hidden.json`: what the agent fence keeps from every command,
  read by `lib/internal/fence/fence-hidden.ts`. Core's secret asks read it
  through the install's current link, to hide the same paths from a
  released command. It names only what every machine may hold: a
  place one machine hides of its own is named in that machine's config
  (`lib/internal/workplace/hidden.ts`), which the fence reads after
  this list each time it is laid and core's secret asks never see:
  a place to keep from a released command too is named to them as
  well, by their own option, and nothing holds the two together.
  `version` changes only when a field changes meaning:
  - `home`: paths from the home folder emptied inside, a trailing `/`
    for a folder emptied whole;
  - `sshKept`: regular expressions naming the files in `~/.ssh` a
    command may read; every other file there is emptied;
  - `npmrc`: npm's settings, from the home folder, read inside only
    as a copy without its tokens.
