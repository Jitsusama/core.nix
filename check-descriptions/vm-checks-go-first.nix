''
  the daemon sits in a cgroup beside its builds, each build in one of its own handed cpu, io,
  memory and pids; a build's qemu goes from idle to normal at nice -10, every thread and a later
  one, and its build's cgroup is weighed at 1000 for CPU and disk, while a compiler's build beside
  it stays idle at 100; a build running a stand-in systemd-nspawn, with no qemu, is weighed at
  1000 and a service in it goes to normal at nice -10; a build asked for from a quest's slice
  takes the slice's weight and follows it; the daemon's own cgroup carries oomd's mark to pass it
  over; ten restarts of the daemon, vm-first looking every 20 ms, each start and leave the builds
  running, the daemon builds again, a build the daemon is restarted under finishes and its
  client is given the valid path it built, a build asking for a range of user ids gets 65,536, a
  uid-range build that makes a cgroup of its own is refused handing it pids with "Permission
  denied" and the daemon restarts beside it, a finished build that wrote 64 MiB is said with at
  least that and its client's command, one that wrote 64 MiB without waiting for the disk says at
  least that between what it wrote and what it left, a build's sync -f is answered as done while
  its sync runs and root's sync -f outside the daemon works, a build carries a signature by
  machine-1 that its public half alone verifies, the secret half root's at mode 600, a stopped
  quest's build is said with its quest, and a stopped build leaves no process nor cgroup
''
