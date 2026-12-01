''
  Btrfs's data chunks are balanced only from 01:00 to 06:00 and while too little of the disk is
  in no chunk, each step ended at 06:00 by the epoch as the clocks go forward or back, stopping
  at the first step that frees enough, going past a step that fails, stopping at half-full
  chunks, saying files must go only when the last finished or failed for want of room,
  whatever an earlier step met, ending well when left short only by full chunks or 06:00, and
  failing when no step finished, the half-full one was killed by day or failed for anything
  but room, or its usage can't be read
''
