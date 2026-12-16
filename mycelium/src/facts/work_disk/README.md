# The Work Disk, in Parts

What `../work_disk.rs` keeps apart from itself:

- `in_time.rs`: a read of one of this machine's disks held to the
  wait it is handed, a second for the work disk, made on a thread of
  its own, one at a time for each folder read; which reads are out,
  and what the log is told as one isn't done in time and as it is
  found ended, of one folder no more than that in ten minutes, the
  reads between counted for the next line.
