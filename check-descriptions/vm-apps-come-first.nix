''
  with no disk named, the system's user.slice holds a 1 ms latency on the drive behind /home,
  through the kernel, and no slice inside the account, machine or system does; every slice's
  io.weight follows its CPU weight but jobs, at systemd's 100, shared work, at 200, the
  account's daemons, at 100 with jobs, and the lenders' offload work, at 1;
  app.slice holds a hard 13% of memory and a soft 20%, session.slice a hard and a soft 4.5 GiB,
  agents.slice a soft 10% and a hard 2 GiB, every slice above them a hard 24% and a soft 38%,
  and jobs is slowed past 26%, a ceiling the sorter raises while jobs fills it and nothing it
  spares waits on memory, and that its unit, not its fall, puts back as it stops; timed work
  sits at 10000 inside idle jobs, and work in jobs can move itself there; a unit work in jobs
  starts with systemd-run, naming no slice, lands in jobs-work.slice; a scope it starts through
  systemd's own systemd-run goes back to the scope of the work that started it, and one with a
  memory ceiling stays; each command written into jobs.service gets a scope of its own in
  jobs-work.slice, at weight 100, with its own swap, and the holder stays;
  one naming a quest pi's sessions weigh goes in that quest's slice under jobs-work.slice at its
  weight for CPU and disk, which follows the file as it changes, and one naming none or an
  unlisted quest stays; two quests' work on one CPU shares it four to one by weight, and one
  alone takes it all; with tiers declared, a quest's work goes in the tier of its nearest ranked
  quest, through the harness's parents file, or in jobs-work-unranked.slice, each tier weighing
  half the one above from 640, its work's OOM score ten lower for each tier above the
  unranked one; a quest whose parent changes tier is said to move and its next work follows;
  and the first tier's work runs about four times the third's on one CPU
''
