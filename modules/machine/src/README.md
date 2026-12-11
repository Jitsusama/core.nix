# The Machine Daemon's Source

One module for each thing the daemon reads, and one for each place's rows:
what a file of the kernel's or a service says, made into records
(`processor.rs`, `memory.rs`, `disk.rs`, `heat.rs`, `supply.rs`,
`firmware.rs` and their like), and the rows a place of the launcher is
served, made of those records (`machine_rows.rs`, `disk_rows.rs`,
`heat_rows.rs`, `power_rows.rs`, `processor_rows.rs`, `telemetry_rows.rs`,
`firmware_rows.rs`). `main.rs` holds the socket and the threads, and `lib.rs`
says in its opening comment what each of the rest is.

Many entries because each reader is one source's records and each rows file
is one place of the launcher, found by its name: grouping them into folders
by kind would put a place's rows away from the readers they are made of,
and several places read one reader. A part that grows parts of its own takes
a folder, as `camera/` and `firmware/` have.
