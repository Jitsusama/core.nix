# The Shaper's Source

One module for each thing the shaper measures, decides or holds: the
uplink's rate (`rate.rs`, `oneway.rs`, `trips.rs`), the queues it puts on a
link (`qdisc/`, `lanes.rs`, `held.rs`), what it sees of the house and the
VPN (`house.rs`, `tunnel.rs`, `pin.rs`, `vpndelay.rs`), what it reads of the
kernel (`kernel/`), what it says (`status.rs`, `why.rs`, `day.rs`) and the
daemon and command line that drive them (`main.rs`, `commands.rs`). A part
that grows parts of its own takes a folder: `classes/`, `kernel/`, `proof/`,
`qdisc/`, `record/` and `status/`.

Many entries because each module answers one question the daemon's step
asks, and the step reads several from every group at once: the rate's
reading feeds the queues, the house and the VPN steer them, and the
status says all of it, so folders by group would split each question from
the ones it is asked beside. The tests sit in each module, or in a
`tests.rs` beside it in its folder.
