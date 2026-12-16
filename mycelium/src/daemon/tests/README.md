# The Daemon Interface's Tests, by Area

The daemon interface's tests past those in `../tests.rs`, each file
a module of it that shares its imports:

- `paced.rs`: watches of two kinds, each told on its own, on a clock
  the test moves. Neither kind is built twice within the time
  between two sends, however the two kinds' words fall, and each
  watch is sent its kind's last change within twice that time.
