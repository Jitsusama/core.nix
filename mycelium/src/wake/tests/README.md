# Cases of Waking a Parked Session

Cases of `../../wake.rs` kept apart from its own `mod tests` for its
length, each a module of it:

- `boots.rs`: which boot a park's marker is of. One that names no
  boot, or whose `boot` is no name, is of this boot where its file
  was written since the machine started, and wakes nothing where it
  was written before.
