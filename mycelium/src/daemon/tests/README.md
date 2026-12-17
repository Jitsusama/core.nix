# The Daemon Interface's Tests, by Area

The daemon interface's tests past those in `../tests.rs`, each file
a module of it that shares its imports:

- `paced.rs`: watches of two kinds, each told on its own, on a clock
  the test moves. Neither kind is built twice within the time
  between two sends, however the two kinds' words fall, and each
  watch is sent its kind's last change within twice that time.
  Kinds whose words fall apart are built at one moment, and a
  watch woken while another kind's waits is sent its change at
  that one's moment, not a wait of its own later. Each kind built
  at such a moment is asked of its daemon as of it. And the kinds
  stay at one moment while they keep moving: where each build takes
  its time, where the kind built last at one moment is asked first
  at the next, and where a page's new watch built a kind between
  two moments. However long a moment's builds took, no watch is
  sent more than ten times in any ten windows.
