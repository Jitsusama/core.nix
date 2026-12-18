# Discovery: Kept Beside It

What `../discovery.rs` keeps beside it, so the file that follows a
node's links files grows no longer.

`woken.rs` holds what wakes a read of those files ahead of the next
by the clock: a change to one of them, heard through its folder,
read a moment after and no oftener than a second apart.

`lines.rs` holds the lines a links file says to dial, as a read by
the clock takes them and as a read a change woke does, which settles
no last line that no newline ends.

`filing.rs` holds what names each machine a links file named, read
after read: which of its lines a read names afresh, and which it
finds gone. A line with a note under it is named afresh as that
note changes, and a line with none at any change to its file. A
comment under a line is its note only where it says the line's
machine started or stopped. A line found under a note that says
its machine is stopped is named as one noted stopped, which its
node leaves undialled, and a note that comes to say so names no
line afresh.

`as_changed.rs` holds cases of a links file read as it changes,
ahead of the next read its node makes by the clock.
